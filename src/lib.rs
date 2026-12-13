#[cfg(test)]
mod acceptance;
mod database;
mod feature_changes;
mod wiring;

pub mod business;
pub mod infrastructure;

use jsonrpc_usecase::{JsonRpcService, RegistrationError};
use std::sync::Arc;

use crate::{
    business::entities::user::user_gateway::SqlxUserGateway,
    infrastructure::{auth::RequestContextBuilder, transaction::configure_postgres_transactions},
};

pub async fn relay_feature_changes() {
    feature_changes::relay_postgres_notifications().await;
}

pub async fn apply_database_migrations() -> Result<(), sqlx::migrate::MigrateError> {
    database::apply_migrations().await
}

pub fn build_service() -> Result<JsonRpcService, RegistrationError> {
    configure_postgres_transactions();
    let context_builder = RequestContextBuilder::new(Arc::new(SqlxUserGateway::new()));

    JsonRpcService::builder()
        .endpoint("/rpc")
        .async_context_builder(move |request| {
            let context_builder = context_builder.clone();

            async move { context_builder.build(request).await }
        })
        .build()
}
