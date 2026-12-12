use crate::business::{
    entities::{
        organization::{
            Organization, organization_gateway::sqlx_organization_gateway::organization_from_row,
        },
        organization_user::{
            OrganizationPermission, OrganizationUser,
            organization_user_gateway::{
                GatewayFuture, OrganizationUserGateway, OrganizationUserGatewayError,
            },
        },
        project::Project,
        user::{User, user_gateway::sqlx_user_gateway::user_from_row},
    },
    error::UserAlreadyPartOfOrganizationError,
};
use crate::infrastructure::transaction::sqlx_transaction_manager::current_connection;
use sqlx::{Row, postgres::PgRow, types::Json};

impl From<sqlx::Error> for OrganizationUserGatewayError {
    fn from(error: sqlx::Error) -> Self {
        Self::Gateway(crate::database::gateway_error_from(error))
    }
}

const MEMBERSHIP_COLUMNS: &str = r#"
    organization.id AS organization_id,
    organization.name AS organization_name,
    organization.slug AS organization_slug,
    organization.archived_at AS organization_archived_at,
    app_user.id, app_user.username, app_user.email, app_user.password,
    app_user.roles, app_user.last_reset_password_request,
    app_user.reset_password_code, organization_user.permissions
"#;

const MEMBERSHIP_JOINS: &str = r#"
    FROM organization_user
    INNER JOIN organization ON organization.id = organization_user.organization_id
    INNER JOIN app_user ON app_user.id = organization_user.user_id
"#;

#[derive(Clone, Default)]
pub struct SqlxOrganizationUserGateway;

impl SqlxOrganizationUserGateway {
    pub fn new() -> Self {
        Self
    }
}

impl OrganizationUserGateway for SqlxOrganizationUserGateway {
    fn find_by_user<'a>(&'a self, user: &'a User) -> GatewayFuture<'a, Vec<Organization>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(
                r#"
                SELECT organization.id, organization.name, organization.slug, organization.archived_at
                FROM organization
                INNER JOIN organization_user ON organization_user.organization_id = organization.id
                WHERE organization_user.user_id = $1
                ORDER BY LOWER(organization.name), organization.id
                "#,
            )
            .bind(user.id)
            .fetch_all(&mut **connection)
            .await?;

            Ok(rows
                .iter()
                .map(|row| organization_from_row(row, ""))
                .collect::<Result<Vec<_>, _>>()?)
        })
    }

    fn find_by_organization<'a>(
        &'a self,
        organization: &'a Organization,
    ) -> GatewayFuture<'a, Vec<OrganizationUser>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(&format!(
                "SELECT {MEMBERSHIP_COLUMNS} {MEMBERSHIP_JOINS}
                 WHERE organization_user.organization_id = $1
                 ORDER BY app_user.username"
            ))
            .bind(organization.id)
            .fetch_all(&mut **connection)
            .await?;

            Ok(rows
                .iter()
                .map(membership_from_row)
                .collect::<Result<Vec<_>, _>>()?)
        })
    }

    fn find_one_by_organization_and_user<'a>(
        &'a self,
        organization: &'a Organization,
        user: &'a User,
    ) -> GatewayFuture<'a, Option<OrganizationUser>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let row = sqlx::query(&format!(
                "SELECT {MEMBERSHIP_COLUMNS} {MEMBERSHIP_JOINS}
                 WHERE organization_user.organization_id = $1 AND organization_user.user_id = $2"
            ))
            .bind(organization.id)
            .bind(user.id)
            .fetch_optional(&mut **connection)
            .await?;

            Ok(row.as_ref().map(membership_from_row).transpose()?)
        })
    }

    fn find_by_project<'a>(
        &'a self,
        project: &'a Project,
    ) -> GatewayFuture<'a, Vec<OrganizationUser>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(&format!(
                "SELECT {MEMBERSHIP_COLUMNS} {MEMBERSHIP_JOINS}
                 INNER JOIN project ON project.organization_id = organization_user.organization_id
                 WHERE project.id = $1
                 ORDER BY app_user.username"
            ))
            .bind(project.id)
            .fetch_all(&mut **connection)
            .await?;

            Ok(rows
                .iter()
                .map(membership_from_row)
                .collect::<Result<Vec<_>, _>>()?)
        })
    }

    fn find_one_by_project_and_user<'a>(
        &'a self,
        project: &'a Project,
        user: &'a User,
    ) -> GatewayFuture<'a, Option<OrganizationUser>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let row = sqlx::query(&format!(
                "SELECT {MEMBERSHIP_COLUMNS} {MEMBERSHIP_JOINS}
                 INNER JOIN project ON project.organization_id = organization_user.organization_id
                 WHERE project.id = $1 AND organization_user.user_id = $2"
            ))
            .bind(project.id)
            .bind(user.id)
            .fetch_optional(&mut **connection)
            .await?;

            Ok(row.as_ref().map(membership_from_row).transpose()?)
        })
    }

    fn save<'a>(&'a self, organization_user: &'a OrganizationUser) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let result = sqlx::query(
                r#"
                INSERT INTO organization_user (organization_id, user_id, permissions)
                VALUES ($1, $2, $3)
                ON CONFLICT (organization_id, user_id) DO NOTHING
                "#,
            )
            .bind(organization_user.organization.id)
            .bind(organization_user.user.id)
            .bind(Json(&organization_user.permissions))
            .execute(&mut **connection)
            .await?;

            if result.rows_affected() == 0 {
                return Err(UserAlreadyPartOfOrganizationError.into());
            }

            Ok(())
        })
    }

    fn update<'a>(&'a self, organization_user: &'a OrganizationUser) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            sqlx::query(
                r#"
                UPDATE organization_user SET permissions = $3
                WHERE organization_id = $1 AND user_id = $2
                "#,
            )
            .bind(organization_user.organization.id)
            .bind(organization_user.user.id)
            .bind(Json(&organization_user.permissions))
            .execute(&mut **connection)
            .await?;

            Ok(())
        })
    }

    fn delete<'a>(&'a self, organization_user: &'a OrganizationUser) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            sqlx::query(
                "DELETE FROM organization_user WHERE organization_id = $1 AND user_id = $2",
            )
            .bind(organization_user.organization.id)
            .bind(organization_user.user.id)
            .execute(&mut **connection)
            .await?;

            Ok(())
        })
    }
}

fn membership_from_row(row: &PgRow) -> Result<OrganizationUser, sqlx::Error> {
    let permissions: Json<Vec<OrganizationPermission>> = row.try_get("permissions")?;

    Ok(OrganizationUser {
        organization: organization_from_row(row, "organization_")?,
        user: user_from_row(row)?,
        permissions: permissions.0,
    })
}
