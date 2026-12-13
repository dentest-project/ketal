use crate::{
    business::{
        entities::{
            assistant_connection::{
                AssistantConnection,
                assistant_connection_gateway::{
                    AssistantConnectionGateway, AssistantConnectionGatewayError, GatewayFuture,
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
use uuid::Uuid;

impl From<sqlx::Error> for AssistantConnectionGatewayError {
    fn from(error: sqlx::Error) -> Self {
        Self::Gateway(crate::database::gateway_error_from(error))
    }
}

const SELECT_CONNECTIONS: &str = r#"
    SELECT assistant_connection.id AS connection_id, assistant_id, assistant_name, scopes,
           refresh_token_hash, refreshable_until, connected_at,
           app_user.id, app_user.username, app_user.email, app_user.password, app_user.roles,
           app_user.last_reset_password_request, app_user.reset_password_code
    FROM assistant_connection
    INNER JOIN app_user ON app_user.id = assistant_connection.user_id
"#;

#[derive(Clone, Default)]
pub struct SqlxAssistantConnectionGateway;

impl SqlxAssistantConnectionGateway {
    pub fn new() -> Self {
        Self
    }
}

impl AssistantConnectionGateway for SqlxAssistantConnectionGateway {
    fn save<'a>(&'a self, connection: &'a AssistantConnection) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let database = current_connection()?;
            let mut database = database.lock().await;
            sqlx::query(
                r#"
                INSERT INTO assistant_connection
                    (id, user_id, assistant_id, assistant_name, scopes, refresh_token_hash,
                     refreshable_until, connected_at)
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
                ON CONFLICT (id) DO UPDATE SET
                    refresh_token_hash = EXCLUDED.refresh_token_hash,
                    refreshable_until = EXCLUDED.refreshable_until
                "#,
            )
            .bind(connection.id)
            .bind(connection.user.id)
            .bind(&connection.assistant_id)
            .bind(&connection.assistant_name)
            .bind(Json(&connection.scopes))
            .bind(&connection.refresh_token_hash)
            .bind(DateTime::<Utc>::from(connection.refreshable_until))
            .bind(DateTime::<Utc>::from(connection.connected_at))
            .execute(&mut **database)
            .await?;

            Ok(())
        })
    }

    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<AssistantConnection>> {
        Box::pin(async move {
            let database = current_connection()?;
            let mut database = database.lock().await;
            let row = sqlx::query(&format!(
                "{SELECT_CONNECTIONS} WHERE assistant_connection.id = $1"
            ))
            .bind(id)
            .fetch_optional(&mut **database)
            .await?;

            Ok(row.as_ref().map(connection_from_row).transpose()?)
        })
    }

    fn find_one_by_refresh_token<'a>(
        &'a self,
        refresh_token: &'a str,
    ) -> GatewayFuture<'a, Option<AssistantConnection>> {
        Box::pin(async move {
            let database = current_connection()?;
            let mut database = database.lock().await;
            let row = sqlx::query(&format!(
                "{SELECT_CONNECTIONS} WHERE assistant_connection.refresh_token_hash = $1"
            ))
            .bind(hashed(refresh_token))
            .fetch_optional(&mut **database)
            .await?;

            Ok(row.as_ref().map(connection_from_row).transpose()?)
        })
    }

    fn find_by_user<'a>(&'a self, user: &'a User) -> GatewayFuture<'a, Vec<AssistantConnection>> {
        Box::pin(async move {
            let database = current_connection()?;
            let mut database = database.lock().await;
            let rows = sqlx::query(&format!(
                "{SELECT_CONNECTIONS} WHERE assistant_connection.user_id = $1 ORDER BY connected_at, assistant_connection.id"
            ))
            .bind(user.id)
            .fetch_all(&mut **database)
            .await?;

            Ok(rows
                .iter()
                .map(connection_from_row)
                .collect::<Result<Vec<_>, sqlx::Error>>()?)
        })
    }

    fn delete<'a>(&'a self, connection: &'a AssistantConnection) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let database = current_connection()?;
            let mut database = database.lock().await;
            sqlx::query("DELETE FROM assistant_connection WHERE id = $1")
                .bind(connection.id)
                .execute(&mut **database)
                .await?;

            Ok(())
        })
    }
}

fn connection_from_row(row: &PgRow) -> Result<AssistantConnection, sqlx::Error> {
    Ok(AssistantConnection {
        id: row.try_get("connection_id")?,
        user: user_from_row(row)?,
        assistant_id: row.try_get("assistant_id")?,
        assistant_name: row.try_get("assistant_name")?,
        scopes: row.try_get::<Json<Vec<AssistantScope>>, _>("scopes")?.0,
        refresh_token_hash: row.try_get("refresh_token_hash")?,
        refreshable_until: row.try_get::<DateTime<Utc>, _>("refreshable_until")?.into(),
        connected_at: row.try_get::<DateTime<Utc>, _>("connected_at")?.into(),
    })
}
