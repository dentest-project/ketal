#[cfg(test)]
pub mod in_memory_assistant_authorization_request_gateway;
pub mod sqlx_assistant_authorization_request_gateway;

#[cfg(test)]
pub use in_memory_assistant_authorization_request_gateway::InMemoryAssistantAuthorizationRequestGateway;
pub use sqlx_assistant_authorization_request_gateway::SqlxAssistantAuthorizationRequestGateway;

use super::AssistantAuthorizationRequest;
use crate::business::error::{GatewayError, UnexpectedError};
use std::{future::Future, pin::Pin};
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum AssistantAuthorizationRequestGatewayError {
    #[error(transparent)]
    Gateway(#[from] GatewayError),
    #[error(transparent)]
    Unexpected(#[from] UnexpectedError),
}

pub type GatewayFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, AssistantAuthorizationRequestGatewayError>> + Send + 'a>>;

pub trait AssistantAuthorizationRequestGateway: Send + Sync {
    fn save<'a>(&'a self, request: &'a AssistantAuthorizationRequest) -> GatewayFuture<'a, ()>;
    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<AssistantAuthorizationRequest>>;
    fn delete<'a>(&'a self, request: &'a AssistantAuthorizationRequest) -> GatewayFuture<'a, ()>;
}
