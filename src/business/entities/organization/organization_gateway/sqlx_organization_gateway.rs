use crate::business::{
    entities::{
        organization::{
            Organization,
            organization_gateway::{GatewayFuture, OrganizationGateway, OrganizationGatewayError},
        },
        project::project_gateway::{ProjectGatewayError, sqlx_project_gateway::delete_projects},
    },
    error::{OrganizationAlreadyExistsError, UnexpectedError},
};
use crate::infrastructure::transaction::sqlx_transaction_manager::current_connection;
use sqlx::{
    Row,
    postgres::PgRow,
    types::chrono::{DateTime, Utc},
};
use std::time::SystemTime;
use uuid::Uuid;

impl From<sqlx::Error> for OrganizationGatewayError {
    fn from(error: sqlx::Error) -> Self {
        if crate::database::is_unique_violation(&error) {
            return OrganizationAlreadyExistsError.into();
        }

        Self::Gateway(crate::database::gateway_error_from(error))
    }
}

#[derive(Clone, Default)]
pub struct SqlxOrganizationGateway;

impl SqlxOrganizationGateway {
    pub fn new() -> Self {
        Self
    }

    fn find_one_where<'a>(
        &'a self,
        condition: &'static str,
        value: String,
    ) -> GatewayFuture<'a, Option<Organization>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let row = sqlx::query(&format!(
                "SELECT id, name, slug, archived_at FROM organization WHERE {condition} LIMIT 1"
            ))
            .bind(value)
            .fetch_optional(&mut **connection)
            .await?;

            Ok(row
                .as_ref()
                .map(|row| organization_from_row(row, ""))
                .transpose()?)
        })
    }
}

impl OrganizationGateway for SqlxOrganizationGateway {
    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<Organization>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let row =
                sqlx::query("SELECT id, name, slug, archived_at FROM organization WHERE id = $1")
                    .bind(id)
                    .fetch_optional(&mut **connection)
                    .await?;

            Ok(row
                .as_ref()
                .map(|row| organization_from_row(row, ""))
                .transpose()?)
        })
    }

    fn find_one_by_name<'a>(&'a self, name: &'a str) -> GatewayFuture<'a, Option<Organization>> {
        self.find_one_where("LOWER(name) = LOWER($1)", name.to_owned())
    }

    fn find_one_by_slug<'a>(&'a self, slug: &'a str) -> GatewayFuture<'a, Option<Organization>> {
        self.find_one_where("slug = $1", slug.to_owned())
    }

    fn save<'a>(&'a self, organization: &'a Organization) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            sqlx::query(
                r#"
                INSERT INTO organization (id, name, slug, archived_at)
                VALUES ($1, $2, $3, $4)
                ON CONFLICT (id) DO UPDATE SET
                    name = EXCLUDED.name,
                    slug = EXCLUDED.slug,
                    archived_at = EXCLUDED.archived_at
                "#,
            )
            .bind(organization.id)
            .bind(&organization.name)
            .bind(&organization.slug)
            .bind(organization.archived_at.map(DateTime::<Utc>::from))
            .execute(&mut **connection)
            .await?;

            Ok(())
        })
    }

    fn delete<'a>(&'a self, organization: &'a Organization) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let project_ids: Vec<Uuid> =
                sqlx::query_scalar("SELECT id FROM project WHERE organization_id = $1")
                    .bind(organization.id)
                    .fetch_all(&mut **connection)
                    .await?;
            delete_projects(&mut connection, &project_ids)
                .await
                .map_err(|error| match error {
                    ProjectGatewayError::Gateway(error) => error.into(),
                    ProjectGatewayError::ProjectAlreadyExists(_)
                    | ProjectGatewayError::Unexpected(_) => {
                        OrganizationGatewayError::from(UnexpectedError)
                    }
                })?;
            for statement in [
                "DELETE FROM organization_issue_tracker_configuration WHERE organization_id = $1",
                "DELETE FROM organization_user WHERE organization_id = $1",
                "DELETE FROM organization WHERE id = $1",
            ] {
                sqlx::query(statement)
                    .bind(organization.id)
                    .execute(&mut **connection)
                    .await?;
            }

            Ok(())
        })
    }
}

pub(crate) fn organization_from_row(
    row: &PgRow,
    prefix: &str,
) -> Result<Organization, sqlx::Error> {
    Ok(Organization {
        id: row.try_get(format!("{prefix}id").as_str())?,
        name: row.try_get(format!("{prefix}name").as_str())?,
        slug: row.try_get(format!("{prefix}slug").as_str())?,
        archived_at: row
            .try_get::<Option<DateTime<Utc>>, _>(format!("{prefix}archived_at").as_str())?
            .map(SystemTime::from),
    })
}
