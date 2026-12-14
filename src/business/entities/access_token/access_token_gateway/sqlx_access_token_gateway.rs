use crate::{
    business::{
        entities::{
            access_token::{
                AccessToken,
                access_token_gateway::{
                    AccessTokenGateway, AccessTokenGatewayError, GatewayFuture,
                },
            },
            assistant_scope::AssistantScope,
            user::{User, user_gateway::sqlx_user_gateway::user_from_row},
        },
        services::secret_generator::hashed,
    },
    infrastructure::transaction::sqlx_transaction_manager::current_connection,
};
use chrono::{DateTime, Utc};
use sqlx::{Row, postgres::PgRow, types::Json};
use std::time::SystemTime;
use uuid::Uuid;

impl From<sqlx::Error> for AccessTokenGatewayError {
    fn from(error: sqlx::Error) -> Self {
        Self::Gateway(crate::database::gateway_error_from(error))
    }
}

const SELECT_ACCESS_TOKENS: &str = r#"
    SELECT access_token.id AS access_token_id, name, scopes, secret_hash, created_at,
           expires_at, last_used_at,
           app_user.id, app_user.username, app_user.email, app_user.password, app_user.roles,
           app_user.last_reset_password_request, app_user.reset_password_code
    FROM access_token
    INNER JOIN app_user ON app_user.id = access_token.user_id
"#;

#[derive(Clone, Default)]
pub struct SqlxAccessTokenGateway;

impl SqlxAccessTokenGateway {
    pub fn new() -> Self {
        Self
    }
}

impl AccessTokenGateway for SqlxAccessTokenGateway {
    fn save<'a>(&'a self, access_token: &'a AccessToken) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let database = current_connection()?;
            let mut database = database.lock().await;
            sqlx::query(
                r#"
                INSERT INTO access_token
                    (id, user_id, name, scopes, secret_hash, created_at, expires_at,
                     last_used_at)
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
                ON CONFLICT (id) DO UPDATE SET
                    last_used_at = EXCLUDED.last_used_at
                "#,
            )
            .bind(access_token.id)
            .bind(access_token.user.id)
            .bind(&access_token.name)
            .bind(Json(&access_token.scopes))
            .bind(&access_token.secret_hash)
            .bind(DateTime::<Utc>::from(access_token.created_at))
            .bind(access_token.expires_at.map(DateTime::<Utc>::from))
            .bind(access_token.last_used_at.map(DateTime::<Utc>::from))
            .execute(&mut **database)
            .await?;

            Ok(())
        })
    }

    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<AccessToken>> {
        Box::pin(async move {
            let database = current_connection()?;
            let mut database = database.lock().await;
            let row = sqlx::query(&format!(
                "{SELECT_ACCESS_TOKENS} WHERE access_token.id = $1"
            ))
            .bind(id)
            .fetch_optional(&mut **database)
            .await?;

            Ok(row.as_ref().map(access_token_from_row).transpose()?)
        })
    }

    fn find_one_by_secret<'a>(&'a self, secret: &'a str) -> GatewayFuture<'a, Option<AccessToken>> {
        Box::pin(async move {
            let database = current_connection()?;
            let mut database = database.lock().await;
            let row = sqlx::query(&format!(
                "{SELECT_ACCESS_TOKENS} WHERE access_token.secret_hash = $1"
            ))
            .bind(hashed(secret))
            .fetch_optional(&mut **database)
            .await?;

            Ok(row.as_ref().map(access_token_from_row).transpose()?)
        })
    }

    fn find_by_user<'a>(&'a self, user: &'a User) -> GatewayFuture<'a, Vec<AccessToken>> {
        Box::pin(async move {
            let database = current_connection()?;
            let mut database = database.lock().await;
            let rows = sqlx::query(&format!(
                "{SELECT_ACCESS_TOKENS} WHERE access_token.user_id = $1 ORDER BY created_at, access_token.id"
            ))
            .bind(user.id)
            .fetch_all(&mut **database)
            .await?;

            Ok(rows
                .iter()
                .map(access_token_from_row)
                .collect::<Result<Vec<_>, sqlx::Error>>()?)
        })
    }

    fn delete<'a>(&'a self, access_token: &'a AccessToken) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let database = current_connection()?;
            let mut database = database.lock().await;
            sqlx::query("DELETE FROM access_token WHERE id = $1")
                .bind(access_token.id)
                .execute(&mut **database)
                .await?;

            Ok(())
        })
    }
}

fn access_token_from_row(row: &PgRow) -> Result<AccessToken, sqlx::Error> {
    Ok(AccessToken {
        id: row.try_get("access_token_id")?,
        user: user_from_row(row)?,
        name: row.try_get("name")?,
        scopes: row.try_get::<Json<Vec<AssistantScope>>, _>("scopes")?.0,
        secret_hash: row.try_get("secret_hash")?,
        created_at: row.try_get::<DateTime<Utc>, _>("created_at")?.into(),
        expires_at: row
            .try_get::<Option<DateTime<Utc>>, _>("expires_at")?
            .map(SystemTime::from),
        last_used_at: row
            .try_get::<Option<DateTime<Utc>>, _>("last_used_at")?
            .map(SystemTime::from),
    })
}
