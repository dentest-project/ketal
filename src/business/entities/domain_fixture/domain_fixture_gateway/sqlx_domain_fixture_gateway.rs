use crate::{
    business::{
        entities::{
            domain_fixture::{
                AssociationValue, DomainFixture, PropertyValue,
                domain_fixture_gateway::{
                    DomainFixtureGateway, DomainFixtureGatewayError, GatewayFuture,
                },
            },
            project::{Project, project_gateway::sqlx_project_gateway::find_projects_by_ids},
        },
        error::{DomainFixtureAlreadyExistsError, UnexpectedError},
    },
    infrastructure::transaction::sqlx_transaction_manager::current_connection,
};
use sqlx::{PgConnection, Row, postgres::PgRow};
use std::collections::HashMap;
use uuid::Uuid;

impl From<sqlx::Error> for DomainFixtureGatewayError {
    fn from(error: sqlx::Error) -> Self {
        if crate::database::is_unique_violation(&error) {
            return DomainFixtureAlreadyExistsError.into();
        }

        Self::Gateway(crate::database::gateway_error_from(error))
    }
}

const SELECT_FIXTURES: &str = "SELECT id, project_id, entity_id, name FROM domain_fixture";

#[derive(Clone, Default)]
pub struct SqlxDomainFixtureGateway;

impl SqlxDomainFixtureGateway {
    pub fn new() -> Self {
        Self
    }
}

impl DomainFixtureGateway for SqlxDomainFixtureGateway {
    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<DomainFixture>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(&format!("{SELECT_FIXTURES} WHERE id = $1"))
                .bind(id)
                .fetch_all(&mut **connection)
                .await?;

            Ok(fixtures_from_rows(&mut connection, &rows).await?.pop())
        })
    }

    fn find_by_project<'a>(
        &'a self,
        project: &'a Project,
    ) -> GatewayFuture<'a, Vec<DomainFixture>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(&format!("{SELECT_FIXTURES} WHERE project_id = $1"))
                .bind(project.id)
                .fetch_all(&mut **connection)
                .await?;

            fixtures_from_rows(&mut connection, &rows).await
        })
    }

    fn save<'a>(&'a self, fixture: &'a DomainFixture) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            sqlx::query(
                "INSERT INTO domain_fixture (id, project_id, entity_id, name) \
                 VALUES ($1, $2, $3, $4) \
                 ON CONFLICT (id) DO UPDATE SET entity_id = EXCLUDED.entity_id, \
                 name = EXCLUDED.name",
            )
            .bind(fixture.id)
            .bind(fixture.project.id)
            .bind(fixture.entity_id)
            .bind(&fixture.name)
            .execute(&mut **connection)
            .await?;
            for statement in [
                "DELETE FROM domain_fixture_property_value WHERE fixture_id = $1",
                "DELETE FROM domain_fixture_association_value WHERE fixture_id = $1",
            ] {
                sqlx::query(statement)
                    .bind(fixture.id)
                    .execute(&mut **connection)
                    .await?;
            }
            for value in &fixture.property_values {
                sqlx::query(
                    "INSERT INTO domain_fixture_property_value \
                     (id, fixture_id, property_id, string_value, integer_value, \
                     decimal_value, boolean_value) VALUES ($1, $2, $3, $4, $5, $6, $7)",
                )
                .bind(value.id)
                .bind(fixture.id)
                .bind(value.property_id)
                .bind(&value.string_value)
                .bind(value.integer_value)
                .bind(&value.decimal_value)
                .bind(value.boolean_value)
                .execute(&mut **connection)
                .await?;
            }
            for value in &fixture.association_values {
                sqlx::query(
                    "INSERT INTO domain_fixture_association_value \
                     (id, fixture_id, association_id, target_fixture_id) VALUES ($1, $2, $3, $4)",
                )
                .bind(value.id)
                .bind(fixture.id)
                .bind(value.association_id)
                .bind(value.target_fixture_id)
                .execute(&mut **connection)
                .await?;
            }

            Ok(())
        })
    }

    fn delete<'a>(&'a self, fixture: &'a DomainFixture) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            for statement in [
                "DELETE FROM domain_fixture_property_value WHERE fixture_id = $1",
                "DELETE FROM domain_fixture_association_value WHERE fixture_id = $1",
                "DELETE FROM domain_fixture WHERE id = $1",
            ] {
                sqlx::query(statement)
                    .bind(fixture.id)
                    .execute(&mut **connection)
                    .await?;
            }

            Ok(())
        })
    }
}

async fn fixtures_from_rows(
    connection: &mut PgConnection,
    rows: &[PgRow],
) -> Result<Vec<DomainFixture>, DomainFixtureGatewayError> {
    let ids = rows
        .iter()
        .map(|row| row.try_get::<Uuid, _>("id"))
        .collect::<Result<Vec<_>, _>>()?;
    let project_ids = rows
        .iter()
        .map(|row| row.try_get::<Uuid, _>("project_id"))
        .collect::<Result<Vec<_>, _>>()?;
    let projects = find_projects_by_ids(connection, &project_ids)
        .await
        .map_err(|_| UnexpectedError)?;
    let mut property_values = property_values_of(connection, &ids).await?;
    let mut association_values = association_values_of(connection, &ids).await?;

    rows.iter()
        .map(|row| {
            let id: Uuid = row.try_get("id")?;

            Ok(DomainFixture {
                id,
                project: projects
                    .get(&row.try_get::<Uuid, _>("project_id")?)
                    .cloned()
                    .ok_or(UnexpectedError)?,
                entity_id: row.try_get("entity_id")?,
                name: row.try_get("name")?,
                property_values: property_values.remove(&id).unwrap_or_default(),
                association_values: association_values.remove(&id).unwrap_or_default(),
            })
        })
        .collect()
}

async fn property_values_of(
    connection: &mut PgConnection,
    fixture_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<PropertyValue>>, DomainFixtureGatewayError> {
    let rows = sqlx::query(
        "SELECT value.id, value.fixture_id, value.property_id, property.name AS property_name, \
         value.string_value, value.integer_value, value.decimal_value, value.boolean_value \
         FROM domain_fixture_property_value value \
         INNER JOIN domain_property property ON property.id = value.property_id \
         WHERE value.fixture_id = ANY($1) ORDER BY property.position, property.name",
    )
    .bind(fixture_ids)
    .fetch_all(&mut *connection)
    .await?;
    let mut values: HashMap<Uuid, Vec<PropertyValue>> = HashMap::new();
    for row in &rows {
        values
            .entry(row.try_get("fixture_id")?)
            .or_default()
            .push(PropertyValue {
                id: row.try_get("id")?,
                property_id: row.try_get("property_id")?,
                property_name: Some(row.try_get("property_name")?),
                string_value: row.try_get("string_value")?,
                integer_value: row.try_get("integer_value")?,
                decimal_value: row.try_get("decimal_value")?,
                boolean_value: row.try_get("boolean_value")?,
            });
    }

    Ok(values)
}

async fn association_values_of(
    connection: &mut PgConnection,
    fixture_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<AssociationValue>>, DomainFixtureGatewayError> {
    let rows = sqlx::query(
        "SELECT value.id, value.fixture_id, value.association_id, \
         association.source_name AS association_name, value.target_fixture_id \
         FROM domain_fixture_association_value value \
         INNER JOIN domain_association association ON association.id = value.association_id \
         INNER JOIN domain_fixture target ON target.id = value.target_fixture_id \
         WHERE value.fixture_id = ANY($1) \
         ORDER BY association.source_position, association.source_name, target.name",
    )
    .bind(fixture_ids)
    .fetch_all(&mut *connection)
    .await?;
    let mut values: HashMap<Uuid, Vec<AssociationValue>> = HashMap::new();
    for row in &rows {
        values
            .entry(row.try_get("fixture_id")?)
            .or_default()
            .push(AssociationValue {
                id: row.try_get("id")?,
                association_id: row.try_get("association_id")?,
                association_name: Some(row.try_get("association_name")?),
                target_fixture_id: row.try_get("target_fixture_id")?,
            });
    }

    Ok(values)
}
