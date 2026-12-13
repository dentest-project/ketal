use crate::{
    business::entities::{
        assistant_authorization_request::{
            AssistantAuthorizationRequest,
            assistant_authorization_request_gateway::{
                AssistantAuthorizationRequestGateway, AssistantAuthorizationRequestGatewayError,
                GatewayFuture,
            },
        },
        assistant_scope::AssistantScope,
    },
    infrastructure::transaction::sqlx_transaction_manager::current_connection,
};
use chrono::{DateTime, Utc};
use sqlx::{Row, postgres::PgRow, types::Json};
use uuid::Uuid;

impl From<sqlx::Error> for AssistantAuthorizationRequestGatewayError {
    fn from(error: sqlx::Error) -> Self {
        Self::Gateway(crate::database::gateway_error_from(error))
    }
}

#[derive(Clone, Default)]
pub struct SqlxAssistantAuthorizationRequestGateway;

impl SqlxAssistantAuthorizationRequestGateway {
    pub fn new() -> Self {
        Self
    }
}

impl AssistantAuthorizationRequestGateway for SqlxAssistantAuthorizationRequestGateway {
    fn save<'a>(&'a self, request: &'a AssistantAuthorizationRequest) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            sqlx::query(
                r#"
                INSERT INTO assistant_authorization_request
                    (id, assistant_id, assistant_name, redirect_uri, state, code_challenge, scopes, requested_at)
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
                "#,
            )
            .bind(request.id)
            .bind(&request.assistant_id)
            .bind(&request.assistant_name)
            .bind(&request.redirect_uri)
            .bind(&request.state)
            .bind(&request.code_challenge)
            .bind(Json(&request.scopes))
            .bind(DateTime::<Utc>::from(request.requested_at))
            .execute(&mut **connection)
            .await?;

            Ok(())
        })
    }

    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<AssistantAuthorizationRequest>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let row = sqlx::query(
                r#"
                SELECT id, assistant_id, assistant_name, redirect_uri, state, code_challenge, scopes, requested_at
                FROM assistant_authorization_request WHERE id = $1
                "#,
            )
            .bind(id)
            .fetch_optional(&mut **connection)
            .await?;

            Ok(row.as_ref().map(request_from_row).transpose()?)
        })
    }

    fn delete<'a>(&'a self, request: &'a AssistantAuthorizationRequest) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            sqlx::query("DELETE FROM assistant_authorization_request WHERE id = $1")
                .bind(request.id)
                .execute(&mut **connection)
                .await?;

            Ok(())
        })
    }
}

fn request_from_row(row: &PgRow) -> Result<AssistantAuthorizationRequest, sqlx::Error> {
    Ok(AssistantAuthorizationRequest {
        id: row.try_get("id")?,
        assistant_id: row.try_get("assistant_id")?,
        assistant_name: row.try_get("assistant_name")?,
        redirect_uri: row.try_get("redirect_uri")?,
        state: row.try_get("state")?,
        code_challenge: row.try_get("code_challenge")?,
        scopes: row.try_get::<Json<Vec<AssistantScope>>, _>("scopes")?.0,
        requested_at: row.try_get::<DateTime<Utc>, _>("requested_at")?.into(),
    })
}
