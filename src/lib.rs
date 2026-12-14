#[cfg(test)]
mod acceptance;
mod database;
mod feature_changes;
mod wiring;

pub mod business;
pub mod infrastructure;

use axum::Router;
use jsonrpc_usecase::{JsonRpcService, RegistrationError};
use std::sync::Arc;

use crate::{
    business::entities::user::user_gateway::SqlxUserGateway,
    infrastructure::{
        auth::{
            AccessTokenAccess, AccessTokenGate, AssistantAccess, AssistantRequestContextBuilder,
            RequestContextBuilder,
        },
        mcp::{self, ToolCatalogueError},
        oauth,
        transaction::configure_postgres_transactions,
    },
};

pub async fn relay_feature_changes() {
    feature_changes::relay_postgres_notifications().await;
}

pub async fn apply_database_migrations() -> Result<(), sqlx::migrate::MigrateError> {
    database::apply_migrations().await
}

pub fn build_service() -> Result<JsonRpcService, RegistrationError> {
    configure_postgres_transactions();
    let context_builder =
        RequestContextBuilder::new(Arc::new(SqlxUserGateway::new()), access_token_access());

    JsonRpcService::builder()
        .endpoint("/rpc")
        .async_context_builder(move |request| {
            let context_builder = context_builder.clone();

            async move { context_builder.build(request).await }
        })
        .build()
}

pub fn guard_against_access_tokens(service: JsonRpcService) -> AccessTokenGate {
    AccessTokenGate::new(service, access_token_access())
}

pub fn build_assistant_service() -> Result<JsonRpcService, RegistrationError> {
    let context_builder =
        AssistantRequestContextBuilder::new(assistant_access(), wiring::user_gateway());

    JsonRpcService::builder()
        .endpoint("/mcp")
        .async_context_builder(move |request| {
            let context_builder = context_builder.clone();

            async move { context_builder.build(request).await }
        })
        .build()
}

pub fn assistant_router(
    service: JsonRpcService,
    assistant_service: JsonRpcService,
    allowed_hosts: Vec<String>,
    client_url: String,
) -> Result<Router, ToolCatalogueError> {
    let authorization_server = wiring::authorization_server();
    let mcp = mcp::router(
        assistant_service,
        assistant_access(),
        authorization_server.clone(),
        allowed_hosts,
    )?;

    Ok(mcp.merge(oauth::router(service, authorization_server, client_url)))
}

fn access_token_access() -> AccessTokenAccess {
    AccessTokenAccess::new(wiring::access_token_gateway())
}

fn assistant_access() -> AssistantAccess {
    AssistantAccess::new(
        wiring::assistant_access_tokens(),
        wiring::assistant_connection_gateway(),
    )
}
