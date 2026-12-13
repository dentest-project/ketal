#[cfg(test)]
pub mod in_memory_assistant_connection_gateway;
pub mod sqlx_assistant_connection_gateway;

#[cfg(test)]
pub use in_memory_assistant_connection_gateway::InMemoryAssistantConnectionGateway;
pub use sqlx_assistant_connection_gateway::SqlxAssistantConnectionGateway;

use super::AssistantConnection;
use crate::business::{
    entities::user::User,
    error::{GatewayError, UnexpectedError},
};
use std::{future::Future, pin::Pin};
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum AssistantConnectionGatewayError {
    #[error(transparent)]
    Gateway(#[from] GatewayError),
    #[error(transparent)]
    Unexpected(#[from] UnexpectedError),
}

pub type GatewayFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, AssistantConnectionGatewayError>> + Send + 'a>>;

pub trait AssistantConnectionGateway: Send + Sync {
    fn save<'a>(&'a self, connection: &'a AssistantConnection) -> GatewayFuture<'a, ()>;
    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<AssistantConnection>>;
    fn find_one_by_refresh_token<'a>(
        &'a self,
        refresh_token: &'a str,
    ) -> GatewayFuture<'a, Option<AssistantConnection>>;
    fn find_by_user<'a>(&'a self, user: &'a User) -> GatewayFuture<'a, Vec<AssistantConnection>>;
    fn delete<'a>(&'a self, connection: &'a AssistantConnection) -> GatewayFuture<'a, ()>;
}
