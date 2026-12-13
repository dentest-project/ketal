#[cfg(test)]
pub mod in_memory_assistant_authorization_code_gateway;
pub mod sqlx_assistant_authorization_code_gateway;

#[cfg(test)]
pub use in_memory_assistant_authorization_code_gateway::InMemoryAssistantAuthorizationCodeGateway;
pub use sqlx_assistant_authorization_code_gateway::SqlxAssistantAuthorizationCodeGateway;

use super::AssistantAuthorizationCode;
use crate::business::error::{GatewayError, UnexpectedError};
use std::{future::Future, pin::Pin};

#[derive(Debug, thiserror::Error)]
pub enum AssistantAuthorizationCodeGatewayError {
    #[error(transparent)]
    Gateway(#[from] GatewayError),
    #[error(transparent)]
    Unexpected(#[from] UnexpectedError),
}

pub type GatewayFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, AssistantAuthorizationCodeGatewayError>> + Send + 'a>>;

pub trait AssistantAuthorizationCodeGateway: Send + Sync {
    fn save<'a>(&'a self, code: &'a AssistantAuthorizationCode) -> GatewayFuture<'a, ()>;
    fn find_one_by_code<'a>(
        &'a self,
        code: &'a str,
    ) -> GatewayFuture<'a, Option<AssistantAuthorizationCode>>;
    fn delete<'a>(&'a self, code: &'a AssistantAuthorizationCode) -> GatewayFuture<'a, ()>;
}
