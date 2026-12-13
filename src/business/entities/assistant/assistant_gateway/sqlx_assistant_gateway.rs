use crate::{
    business::entities::assistant::{
        Assistant,
        assistant_gateway::{AssistantGateway, AssistantGatewayError, GatewayFuture},
    },
    infrastructure::transaction::sqlx_transaction_manager::current_connection,
};
use sqlx::{Row, postgres::PgRow, types::Json};

impl From<sqlx::Error> for AssistantGatewayError {
    fn from(error: sqlx::Error) -> Self {
        Self::Gateway(crate::database::gateway_error_from(error))
    }
}

#[derive(Clone, Default)]
pub struct SqlxAssistantGateway;

impl SqlxAssistantGateway {
    pub fn new() -> Self {
        Self
    }
}

impl AssistantGateway for SqlxAssistantGateway {
    fn save<'a>(&'a self, assistant: &'a Assistant) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            sqlx::query(
                r#"
                INSERT INTO assistant (id, name, redirect_uris) VALUES ($1, $2, $3)
                ON CONFLICT (id) DO UPDATE SET name = EXCLUDED.name, redirect_uris = EXCLUDED.redirect_uris
                "#,
            )
            .bind(&assistant.id)
            .bind(&assistant.name)
            .bind(Json(&assistant.redirect_uris))
            .execute(&mut **connection)
            .await?;

            Ok(())
        })
    }

    fn find_one_by_id<'a>(&'a self, id: &'a str) -> GatewayFuture<'a, Option<Assistant>> {
        Box::pin(async move {
            let connection = current_connection()?;
            let mut connection = connection.lock().await;
            let row = sqlx::query("SELECT id, name, redirect_uris FROM assistant WHERE id = $1")
                .bind(id)
                .fetch_optional(&mut **connection)
                .await?;

            Ok(row.as_ref().map(assistant_from_row).transpose()?)
        })
    }
}

fn assistant_from_row(row: &PgRow) -> Result<Assistant, sqlx::Error> {
    Ok(Assistant {
        id: row.try_get("id")?,
        name: row.try_get("name")?,
        redirect_uris: row.try_get::<Json<Vec<String>>, _>("redirect_uris")?.0,
    })
}
