use crate::{
    business::entities::{
        organization::Organization,
        user::{
            User,
            user_gateway::{GatewayFuture, UserGateway, UserGatewayError},
        },
    },
    infrastructure::transaction::sqlx_transaction_manager::current_connection,
};
use sqlx::{
    Row,
    postgres::PgRow,
    types::{
        Json,
        chrono::{DateTime, Utc},
    },
};
use uuid::Uuid;

impl From<sqlx::Error> for UserGatewayError {
    fn from(error: sqlx::Error) -> Self {
        Self::Gateway(crate::database::gateway_error_from(error))
    }
}

#[derive(Clone, Default)]
pub struct SqlxUserGateway;

impl SqlxUserGateway {
    pub fn new() -> Self {
        Self
    }
}

impl UserGateway for SqlxUserGateway {
    fn delete<'a>(&'a self, user: &'a User) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            for statement in [
                "DELETE FROM organization_user WHERE user_id = $1",
                "DELETE FROM project_user WHERE user_id = $1",
                "DELETE FROM app_user WHERE id = $1",
            ] {
                sqlx::query(statement)
                    .bind(user.id)
                    .execute(&mut **connection)
                    .await?;
            }

            Ok(())
        })
    }

    fn find_by_username_containing<'a>(&'a self, text: &'a str) -> GatewayFuture<'a, Vec<User>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(
                r#"
                SELECT id, username, email, password, roles,
                       last_reset_password_request, reset_password_code
                FROM app_user
                WHERE STRPOS(LOWER(username), LOWER($1)) > 0
                ORDER BY username
                "#,
            )
            .bind(text)
            .fetch_all(&mut **connection)
            .await?;

            Ok(rows.iter().map(user_from_row).collect::<Result<_, _>>()?)
        })
    }

    fn find_members_of_organization_by_username_containing<'a>(
        &'a self,
        organization: &'a Organization,
        text: &'a str,
    ) -> GatewayFuture<'a, Vec<User>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let rows = sqlx::query(
                r#"
                SELECT app_user.id, app_user.username, app_user.email, app_user.password,
                       app_user.roles, app_user.last_reset_password_request,
                       app_user.reset_password_code
                FROM app_user
                INNER JOIN organization_user ON organization_user.user_id = app_user.id
                WHERE organization_user.organization_id = $1
                    AND STRPOS(LOWER(app_user.username), LOWER($2)) > 0
                ORDER BY app_user.username
                "#,
            )
            .bind(organization.id)
            .bind(text)
            .fetch_all(&mut **connection)
            .await?;

            Ok(rows.iter().map(user_from_row).collect::<Result<_, _>>()?)
        })
    }

    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<User>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let row = sqlx::query(
                r#"
                SELECT
                    id,
                    username,
                    email,
                    password,
                    roles,
                    last_reset_password_request,
                    reset_password_code
                FROM app_user
                WHERE id = $1
                "#,
            )
            .bind(id)
            .fetch_optional(&mut **connection)
            .await?;

            Ok(row.map(|row| user_from_row(&row)).transpose()?)
        })
    }

    fn save<'a>(&'a self, user: &'a User) -> GatewayFuture<'a, ()> {
        let id = user.id;
        let username = user.username.clone();
        let email = user.email.clone();
        let password = user.password.clone();
        let roles = user.roles.clone();
        let last_reset_password_request =
            user.last_reset_password_request.map(DateTime::<Utc>::from);
        let reset_password_code = user.reset_password_code.clone();

        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            sqlx::query(
                r#"
                INSERT INTO app_user (
                    id,
                    username,
                    email,
                    password,
                    roles,
                    last_reset_password_request,
                    reset_password_code
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7)
                ON CONFLICT (id) DO UPDATE
                SET
                    username = EXCLUDED.username,
                    email = EXCLUDED.email,
                    password = EXCLUDED.password,
                    roles = EXCLUDED.roles,
                    last_reset_password_request = EXCLUDED.last_reset_password_request,
                    reset_password_code = EXCLUDED.reset_password_code
                "#,
            )
            .bind(id)
            .bind(username)
            .bind(email)
            .bind(password)
            .bind(Json(roles))
            .bind(last_reset_password_request)
            .bind(reset_password_code)
            .execute(&mut **connection)
            .await?;

            Ok(())
        })
    }

    fn find_one_by_username<'a>(&'a self, username: &'a str) -> GatewayFuture<'a, Option<User>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let row = sqlx::query(
                r#"
                SELECT
                    id,
                    username,
                    email,
                    password,
                    roles,
                    last_reset_password_request,
                    reset_password_code
                FROM app_user
                WHERE LOWER(username) = LOWER($1)
                LIMIT 1
                "#,
            )
            .bind(username)
            .fetch_optional(&mut **connection)
            .await?;

            Ok(row.map(|row| user_from_row(&row)).transpose()?)
        })
    }

    fn find_one_by_email_or_username<'a>(
        &'a self,
        email: &'a str,
        username: &'a str,
    ) -> GatewayFuture<'a, Option<User>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let row = sqlx::query(
                r#"
                SELECT
                    id,
                    username,
                    email,
                    password,
                    roles,
                    last_reset_password_request,
                    reset_password_code
                FROM app_user
                WHERE LOWER(email) = LOWER($1) OR LOWER(username) = LOWER($2)
                LIMIT 1
                "#,
            )
            .bind(email)
            .bind(username)
            .fetch_optional(&mut **connection)
            .await?;

            Ok(row.map(|row| user_from_row(&row)).transpose()?)
        })
    }

    fn find_one_by_email_or_username_excluding_user<'a>(
        &'a self,
        email: &'a str,
        username: &'a str,
        excluded_user: &'a User,
    ) -> GatewayFuture<'a, Option<User>> {
        let excluded_user_id = excluded_user.id;

        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let row = sqlx::query(
                r#"
                SELECT
                    id,
                    username,
                    email,
                    password,
                    roles,
                    last_reset_password_request,
                    reset_password_code
                FROM app_user
                WHERE id != $1
                    AND (LOWER(email) = LOWER($2) OR LOWER(username) = LOWER($3))
                LIMIT 1
                "#,
            )
            .bind(excluded_user_id)
            .bind(email)
            .bind(username)
            .fetch_optional(&mut **connection)
            .await?;

            Ok(row.map(|row| user_from_row(&row)).transpose()?)
        })
    }

    fn find_one_by_reset_password_code<'a>(
        &'a self,
        reset_password_code: &'a str,
    ) -> GatewayFuture<'a, Option<User>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let row = sqlx::query(
                r#"
                SELECT
                    id,
                    username,
                    email,
                    password,
                    roles,
                    last_reset_password_request,
                    reset_password_code
                FROM app_user
                WHERE reset_password_code = $1
                LIMIT 1
                "#,
            )
            .bind(reset_password_code)
            .fetch_optional(&mut **connection)
            .await?;

            Ok(row.map(|row| user_from_row(&row)).transpose()?)
        })
    }
}

pub(crate) fn user_from_row(row: &PgRow) -> Result<User, sqlx::Error> {
    Ok(User {
        id: row.try_get("id")?,
        username: row.try_get("username")?,
        email: row.try_get("email")?,
        password: row.try_get("password")?,
        roles: row.try_get::<Json<Vec<String>>, _>("roles")?.0,
        last_reset_password_request: row
            .try_get::<Option<DateTime<Utc>>, _>("last_reset_password_request")?
            .map(Into::into),
        reset_password_code: row.try_get("reset_password_code")?,
    })
}
