use crate::{
    business::{
        entities::{
            assistant_authorization_code::{
                AssistantAuthorizationCode,
                assistant_authorization_code_gateway::{
                    AssistantAuthorizationCodeGateway, AssistantAuthorizationCodeGatewayError,
                    GatewayFuture,
                },
            },
            assistant_scope::AssistantScope,
            user::user_gateway::sqlx_user_gateway::user_from_row,
        },
        services::secret_generator::hashed,
    },
    infrastructure::transaction::sqlx_transaction_manager::current_connection,
};
use chrono::{DateTime, Utc};
use sqlx::{Row, postgres::PgRow, types::Json};

impl From<sqlx::Error> for AssistantAuthorizationCodeGatewayError {
    fn from(error: sqlx::Error) -> Self {
        Self::Gateway(crate::database::gateway_error_from(error))
    }
}

#[derive(Clone, Default)]
pub struct SqlxAssistantAuthorizationCodeGateway;

impl SqlxAssistantAuthorizationCodeGateway {
    pub fn new() -> Self {
        Self
    }
}

impl AssistantAuthorizationCodeGateway for SqlxAssistantAuthorizationCodeGateway {
    fn save<'a>(&'a self, code: &'a AssistantAuthorizationCode) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            sqlx::query(
                r#"
                INSERT INTO assistant_authorization_code
                    (id, code_hash, user_id, assistant_id, assistant_name, redirect_uri, state,
                     code_challenge, scopes, issued_at)
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
                "#,
            )
            .bind(code.id)
            .bind(&code.code_hash)
            .bind(code.user.id)
            .bind(&code.assistant_id)
            .bind(&code.assistant_name)
            .bind(&code.redirect_uri)
            .bind(&code.state)
            .bind(&code.code_challenge)
            .bind(Json(&code.scopes))
            .bind(DateTime::<Utc>::from(code.issued_at))
            .execute(&mut **connection)
            .await?;

            Ok(())
        })
    }

    fn find_one_by_code<'a>(
        &'a self,
        code: &'a str,
    ) -> GatewayFuture<'a, Option<AssistantAuthorizationCode>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let row = sqlx::query(
                r#"
                SELECT assistant_authorization_code.id AS code_id, code_hash, assistant_id,
                       assistant_name, redirect_uri, state, code_challenge, scopes, issued_at,
                       app_user.id, app_user.username, app_user.email, app_user.password,
                       app_user.roles, app_user.last_reset_password_request,
                       app_user.reset_password_code
                FROM assistant_authorization_code
                INNER JOIN app_user ON app_user.id = assistant_authorization_code.user_id
                WHERE code_hash = $1
                "#,
            )
            .bind(hashed(code))
            .fetch_optional(&mut **connection)
            .await?;

            Ok(row.as_ref().map(code_from_row).transpose()?)
        })
    }

    fn delete<'a>(&'a self, code: &'a AssistantAuthorizationCode) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            sqlx::query("DELETE FROM assistant_authorization_code WHERE id = $1")
                .bind(code.id)
                .execute(&mut **connection)
                .await?;

            Ok(())
        })
    }
}

fn code_from_row(row: &PgRow) -> Result<AssistantAuthorizationCode, sqlx::Error> {
    Ok(AssistantAuthorizationCode {
        id: row.try_get("code_id")?,
        code_hash: row.try_get("code_hash")?,
        user: user_from_row(row)?,
        assistant_id: row.try_get("assistant_id")?,
        assistant_name: row.try_get("assistant_name")?,
        redirect_uri: row.try_get("redirect_uri")?,
        state: row.try_get("state")?,
        code_challenge: row.try_get("code_challenge")?,
        scopes: row.try_get::<Json<Vec<AssistantScope>>, _>("scopes")?.0,
        issued_at: row.try_get::<DateTime<Utc>, _>("issued_at")?.into(),
    })
}
