use crate::{
    business::{
        entities::{
            domain_entity::{
                DomainAssociation, DomainEntity, DomainProperty, PropertyConstraint,
                domain_entity_gateway::{
                    DomainEntityGateway, DomainEntityGatewayError, GatewayFuture,
                },
            },
            project::{Project, project_gateway::sqlx_project_gateway::find_projects_by_ids},
        },
        error::{DomainEntityAlreadyExistsError, UnexpectedError},
    },
    database::{choice_of, text_of},
    infrastructure::transaction::sqlx_transaction_manager::current_connection,
};
use sqlx::{PgConnection, Row, postgres::PgRow};
use std::collections::HashMap;
use uuid::Uuid;

impl From<sqlx::Error> for DomainEntityGatewayError {
    fn from(error: sqlx::Error) -> Self {
        if crate::database::is_unique_violation(&error) {
            return DomainEntityAlreadyExistsError.into();
        }

        Self::Gateway(crate::database::gateway_error_from(error))
    }
}

const SELECT_ENTITIES: &str = "SELECT id, project_id, name, description FROM domain_entity";

#[derive(Clone, Default)]
pub struct SqlxDomainEntityGateway;

impl SqlxDomainEntityGateway {
    pub fn new() -> Self {
        Self
    }
}

impl DomainEntityGateway for SqlxDomainEntityGateway {
    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<DomainEntity>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(&format!("{SELECT_ENTITIES} WHERE id = $1"))
                .bind(id)
                .fetch_all(&mut **connection)
                .await?;

            Ok(entities_from_rows(&mut connection, &rows).await?.pop())
        })
    }

    fn find_by_project<'a>(&'a self, project: &'a Project) -> GatewayFuture<'a, Vec<DomainEntity>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(&format!("{SELECT_ENTITIES} WHERE project_id = $1"))
                .bind(project.id)
                .fetch_all(&mut **connection)
                .await?;
            let mut entities = entities_from_rows(&mut connection, &rows).await?;
            entities.sort_by(DomainEntity::compare_for_listing);

            Ok(entities)
        })
    }

    fn save<'a>(&'a self, entity: &'a DomainEntity) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            sqlx::query(
                "INSERT INTO domain_entity (id, project_id, name, description) \
                 VALUES ($1, $2, $3, $4) \
                 ON CONFLICT (id) DO UPDATE SET name = EXCLUDED.name, \
                 description = EXCLUDED.description",
            )
            .bind(entity.id)
            .bind(entity.project.id)
            .bind(&entity.name)
            .bind(&entity.description)
            .execute(&mut **connection)
            .await?;
            save_properties(&mut connection, entity).await?;
            save_associations(&mut connection, entity).await?;

            Ok(())
        })
    }

    fn delete<'a>(&'a self, entity: &'a DomainEntity) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            const FIXTURES: &str = "SELECT id FROM domain_fixture WHERE entity_id = $1";
            const ASSOCIATIONS: &str = "SELECT id FROM domain_association \
                WHERE source_entity_id = $1 OR target_entity_id = $1";
            for statement in [
                format!(
                    "DELETE FROM domain_fixture_association_value WHERE fixture_id IN ({FIXTURES}) \
                     OR target_fixture_id IN ({FIXTURES}) OR association_id IN ({ASSOCIATIONS})"
                ),
                format!(
                    "DELETE FROM domain_fixture_property_value WHERE fixture_id IN ({FIXTURES})"
                ),
                "DELETE FROM domain_fixture WHERE entity_id = $1".to_owned(),
                "DELETE FROM domain_property_constraint WHERE property_id IN \
                 (SELECT id FROM domain_property WHERE entity_id = $1)"
                    .to_owned(),
                "DELETE FROM domain_property WHERE entity_id = $1".to_owned(),
                format!("DELETE FROM domain_association WHERE id IN ({ASSOCIATIONS})"),
                "DELETE FROM domain_entity WHERE id = $1".to_owned(),
            ] {
                sqlx::query(&statement)
                    .bind(entity.id)
                    .execute(&mut **connection)
                    .await?;
            }

            Ok(())
        })
    }
}

async fn save_properties(
    connection: &mut PgConnection,
    entity: &DomainEntity,
) -> Result<(), DomainEntityGatewayError> {
    let property_ids: Vec<Uuid> = entity
        .properties
        .iter()
        .map(|property| property.id)
        .collect();
    sqlx::query(
        "DELETE FROM domain_property_constraint WHERE property_id IN \
         (SELECT id FROM domain_property WHERE entity_id = $1)",
    )
    .bind(entity.id)
    .execute(&mut *connection)
    .await?;
    sqlx::query("DELETE FROM domain_property WHERE entity_id = $1 AND NOT (id = ANY($2))")
        .bind(entity.id)
        .bind(&property_ids)
        .execute(&mut *connection)
        .await?;
    sqlx::query("UPDATE domain_property SET name = id::text WHERE entity_id = $1")
        .bind(entity.id)
        .execute(&mut *connection)
        .await?;
    for property in &entity.properties {
        sqlx::query(
            "INSERT INTO domain_property \
             (id, entity_id, name, description, position, type, nullable) \
             VALUES ($1, $2, $3, $4, $5, $6, $7) \
             ON CONFLICT (id) DO UPDATE SET name = EXCLUDED.name, \
             description = EXCLUDED.description, position = EXCLUDED.position, \
             type = EXCLUDED.type, nullable = EXCLUDED.nullable",
        )
        .bind(property.id)
        .bind(entity.id)
        .bind(&property.name)
        .bind(&property.description)
        .bind(property.position)
        .bind(text_of(&property.kind)?)
        .bind(property.nullable)
        .execute(&mut *connection)
        .await?;
        for constraint in &property.constraints {
            sqlx::query(
                "INSERT INTO domain_property_constraint \
                 (id, property_id, kind, string_value, integer_value, decimal_value, format) \
                 VALUES ($1, $2, $3, $4, $5, $6::numeric, $7)",
            )
            .bind(constraint.id)
            .bind(property.id)
            .bind(text_of(&constraint.kind)?)
            .bind(&constraint.string_value)
            .bind(constraint.integer_value)
            .bind(&constraint.decimal_value)
            .bind(constraint.format.as_ref().map(text_of).transpose()?)
            .execute(&mut *connection)
            .await?;
        }
    }

    Ok(())
}

async fn save_associations(
    connection: &mut PgConnection,
    entity: &DomainEntity,
) -> Result<(), DomainEntityGatewayError> {
    let association_ids: Vec<Uuid> = entity
        .associations
        .iter()
        .map(|association| association.id)
        .collect();
    sqlx::query(
        "DELETE FROM domain_association WHERE source_entity_id = $1 AND NOT (id = ANY($2))",
    )
    .bind(entity.id)
    .bind(&association_ids)
    .execute(&mut *connection)
    .await?;
    sqlx::query("UPDATE domain_association SET source_name = id::text WHERE source_entity_id = $1")
        .bind(entity.id)
        .execute(&mut *connection)
        .await?;
    for association in &entity.associations {
        sqlx::query(
            "INSERT INTO domain_association \
             (id, source_entity_id, source_name, source_cardinality, source_position, \
             target_entity_id, target_name, target_cardinality, target_position, description) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) \
             ON CONFLICT (id) DO UPDATE SET source_name = EXCLUDED.source_name, \
             source_cardinality = EXCLUDED.source_cardinality, \
             source_position = EXCLUDED.source_position, \
             target_entity_id = EXCLUDED.target_entity_id, target_name = EXCLUDED.target_name, \
             target_cardinality = EXCLUDED.target_cardinality, \
             target_position = EXCLUDED.target_position, description = EXCLUDED.description",
        )
        .bind(association.id)
        .bind(entity.id)
        .bind(&association.source_name)
        .bind(text_of(&association.source_cardinality)?)
        .bind(association.source_position)
        .bind(association.target_entity_id)
        .bind(&association.target_name)
        .bind(text_of(&association.target_cardinality)?)
        .bind(association.target_position)
        .bind(&association.description)
        .execute(&mut *connection)
        .await?;
    }

    Ok(())
}

async fn entities_from_rows(
    connection: &mut PgConnection,
    rows: &[PgRow],
) -> Result<Vec<DomainEntity>, DomainEntityGatewayError> {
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
    let mut properties = properties_of(connection, &ids).await?;
    let mut associations = associations_of(connection, &ids).await?;

    rows.iter()
        .map(|row| {
            let id: Uuid = row.try_get("id")?;

            Ok(DomainEntity {
                id,
                project: projects
                    .get(&row.try_get::<Uuid, _>("project_id")?)
                    .cloned()
                    .ok_or(UnexpectedError)?,
                name: row.try_get("name")?,
                description: row.try_get("description")?,
                properties: properties.remove(&id).unwrap_or_default(),
                associations: associations.remove(&id).unwrap_or_default(),
            })
        })
        .collect()
}

async fn properties_of(
    connection: &mut PgConnection,
    entity_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<DomainProperty>>, DomainEntityGatewayError> {
    let rows = sqlx::query(
        "SELECT id, entity_id, name, description, position, type, nullable \
         FROM domain_property WHERE entity_id = ANY($1) ORDER BY position, name",
    )
    .bind(entity_ids)
    .fetch_all(&mut *connection)
    .await?;
    let property_ids = rows
        .iter()
        .map(|row| row.try_get::<Uuid, _>("id"))
        .collect::<Result<Vec<_>, _>>()?;
    let mut constraints = constraints_of(connection, &property_ids).await?;
    let mut properties: HashMap<Uuid, Vec<DomainProperty>> = HashMap::new();
    for row in &rows {
        let id: Uuid = row.try_get("id")?;
        properties
            .entry(row.try_get("entity_id")?)
            .or_default()
            .push(DomainProperty {
                id,
                name: row.try_get("name")?,
                description: row.try_get("description")?,
                position: row.try_get("position")?,
                kind: choice_of(row.try_get("type")?)?,
                nullable: row.try_get("nullable")?,
                constraints: constraints.remove(&id).unwrap_or_default(),
            });
    }

    Ok(properties)
}

async fn constraints_of(
    connection: &mut PgConnection,
    property_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<PropertyConstraint>>, DomainEntityGatewayError> {
    let rows = sqlx::query(
        "SELECT id, property_id, kind, string_value, integer_value, \
         decimal_value::text AS decimal_value, format \
         FROM domain_property_constraint WHERE property_id = ANY($1) ORDER BY kind",
    )
    .bind(property_ids)
    .fetch_all(&mut *connection)
    .await?;
    let mut constraints: HashMap<Uuid, Vec<PropertyConstraint>> = HashMap::new();
    for row in &rows {
        constraints
            .entry(row.try_get("property_id")?)
            .or_default()
            .push(PropertyConstraint {
                id: row.try_get("id")?,
                kind: choice_of(row.try_get("kind")?)?,
                string_value: row.try_get("string_value")?,
                integer_value: row.try_get("integer_value")?,
                decimal_value: row
                    .try_get::<Option<String>, _>("decimal_value")?
                    .map(crate::business::entities::domain_entity::temporal::canonical_decimal),
                format: row
                    .try_get::<Option<String>, _>("format")?
                    .map(choice_of)
                    .transpose()?,
            });
    }

    Ok(constraints)
}

async fn associations_of(
    connection: &mut PgConnection,
    entity_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<DomainAssociation>>, DomainEntityGatewayError> {
    let rows = sqlx::query(
        "SELECT id, source_entity_id, source_name, source_cardinality, source_position, \
         target_entity_id, target_name, target_cardinality, target_position, description \
         FROM domain_association WHERE source_entity_id = ANY($1) \
         ORDER BY source_position, source_name",
    )
    .bind(entity_ids)
    .fetch_all(&mut *connection)
    .await?;
    let mut associations: HashMap<Uuid, Vec<DomainAssociation>> = HashMap::new();
    for row in &rows {
        associations
            .entry(row.try_get("source_entity_id")?)
            .or_default()
            .push(DomainAssociation {
                id: row.try_get("id")?,
                source_name: row.try_get("source_name")?,
                source_cardinality: choice_of(row.try_get("source_cardinality")?)?,
                source_position: row.try_get("source_position")?,
                target_entity_id: row.try_get("target_entity_id")?,
                target_name: row.try_get("target_name")?,
                target_cardinality: choice_of(row.try_get("target_cardinality")?)?,
                target_position: row.try_get("target_position")?,
                description: row.try_get("description")?,
            });
    }

    Ok(associations)
}
