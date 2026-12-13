use crate::{
    business::{
        entities::{
            project::{Project, project_gateway::sqlx_project_gateway::find_projects_by_ids},
            project_user::{
                ProjectPermission, ProjectUser,
                project_user_gateway::{
                    GatewayFuture, ProjectUserGateway, ProjectUserGatewayError,
                },
            },
            user::{User, user_gateway::sqlx_user_gateway::user_from_row},
        },
        error::{UnexpectedError, UserAlreadyPartOfProjectError},
    },
    infrastructure::transaction::sqlx_transaction_manager::current_connection,
};
use sqlx::{PgConnection, Row, postgres::PgRow, types::Json};
use uuid::Uuid;

impl From<sqlx::Error> for ProjectUserGatewayError {
    fn from(error: sqlx::Error) -> Self {
        Self::Gateway(crate::database::gateway_error_from(error))
    }
}

const SELECT_MEMBERSHIPS: &str = r#"
    SELECT project_user.project_id, project_user.permissions, project_user.token,
           app_user.id, app_user.username, app_user.email, app_user.password,
           app_user.roles, app_user.last_reset_password_request, app_user.reset_password_code
    FROM project_user
    INNER JOIN app_user ON app_user.id = project_user.user_id
"#;

#[derive(Clone, Default)]
pub struct SqlxProjectUserGateway;

impl SqlxProjectUserGateway {
    pub fn new() -> Self {
        Self
    }
}

impl ProjectUserGateway for SqlxProjectUserGateway {
    fn find_one_by_project_and_user<'a>(
        &'a self,
        project: &'a Project,
        user: &'a User,
    ) -> GatewayFuture<'a, Option<ProjectUser>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(&format!(
                "{SELECT_MEMBERSHIPS} WHERE project_user.project_id = $1 AND project_user.user_id = $2"
            ))
            .bind(project.id)
            .bind(user.id)
            .fetch_all(&mut **connection)
            .await?;

            Ok(memberships_from_rows(&mut connection, &rows).await?.pop())
        })
    }

    fn find_one_by_pull_token<'a>(
        &'a self,
        pull_token: &'a str,
    ) -> GatewayFuture<'a, Option<ProjectUser>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(&format!(
                "{SELECT_MEMBERSHIPS} WHERE project_user.token = $1 AND project_user.token <> ''"
            ))
            .bind(pull_token)
            .fetch_all(&mut **connection)
            .await?;

            Ok(memberships_from_rows(&mut connection, &rows).await?.pop())
        })
    }

    fn find_by_project<'a>(&'a self, project: &'a Project) -> GatewayFuture<'a, Vec<ProjectUser>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(&format!(
                "{SELECT_MEMBERSHIPS} WHERE project_user.project_id = $1 ORDER BY app_user.username"
            ))
            .bind(project.id)
            .fetch_all(&mut **connection)
            .await?;

            memberships_from_rows(&mut connection, &rows).await
        })
    }

    fn find_by_user<'a>(&'a self, user: &'a User) -> GatewayFuture<'a, Vec<ProjectUser>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(&format!(
                "{SELECT_MEMBERSHIPS} WHERE project_user.user_id = $1"
            ))
            .bind(user.id)
            .fetch_all(&mut **connection)
            .await?;

            memberships_from_rows(&mut connection, &rows).await
        })
    }

    fn save<'a>(&'a self, project_user: &'a ProjectUser) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let existing: Option<Uuid> = sqlx::query_scalar(
                "SELECT user_id FROM project_user WHERE project_id = $1 AND user_id = $2",
            )
            .bind(project_user.project.id)
            .bind(project_user.user.id)
            .fetch_optional(&mut **connection)
            .await?;

            if existing.is_some() {
                return Err(UserAlreadyPartOfProjectError.into());
            }

            sqlx::query(
                r#"
                INSERT INTO project_user (project_id, user_id, permissions, token)
                VALUES ($1, $2, $3, $4)
                "#,
            )
            .bind(project_user.project.id)
            .bind(project_user.user.id)
            .bind(Json(&project_user.permissions))
            .bind(&project_user.pull_token)
            .execute(&mut **connection)
            .await?;

            Ok(())
        })
    }

    fn update<'a>(&'a self, project_user: &'a ProjectUser) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            sqlx::query(
                r#"
                UPDATE project_user SET permissions = $3, token = $4
                WHERE project_id = $1 AND user_id = $2
                "#,
            )
            .bind(project_user.project.id)
            .bind(project_user.user.id)
            .bind(Json(&project_user.permissions))
            .bind(&project_user.pull_token)
            .execute(&mut **connection)
            .await?;

            Ok(())
        })
    }

    fn delete<'a>(&'a self, project_user: &'a ProjectUser) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            sqlx::query("DELETE FROM project_user WHERE project_id = $1 AND user_id = $2")
                .bind(project_user.project.id)
                .bind(project_user.user.id)
                .execute(&mut **connection)
                .await?;

            Ok(())
        })
    }
}

async fn memberships_from_rows(
    connection: &mut PgConnection,
    rows: &[PgRow],
) -> Result<Vec<ProjectUser>, ProjectUserGatewayError> {
    let project_ids = rows
        .iter()
        .map(|row| row.try_get::<Uuid, _>("project_id"))
        .collect::<Result<Vec<_>, _>>()?;
    let projects = find_projects_by_ids(connection, &project_ids)
        .await
        .map_err(|_| UnexpectedError)?;

    rows.iter()
        .map(|row| {
            let permissions: Json<Vec<ProjectPermission>> = row.try_get("permissions")?;
            let project = projects
                .get(&row.try_get::<Uuid, _>("project_id")?)
                .cloned()
                .ok_or(UnexpectedError)?;

            Ok(ProjectUser {
                project,
                user: user_from_row(row)?,
                permissions: permissions.0,
                pull_token: row.try_get("token")?,
            })
        })
        .collect()
}
