#[cfg(test)]
pub mod in_memory_assistant_gateway;
pub mod sqlx_assistant_gateway;

#[cfg(test)]
pub use in_memory_assistant_gateway::InMemoryAssistantGateway;
pub use sqlx_assistant_gateway::SqlxAssistantGateway;

use super::Assistant;
use crate::business::error::{GatewayError, UnexpectedError};
use std::{future::Future, pin::Pin};

#[derive(Debug, thiserror::Error)]
pub enum AssistantGatewayError {
    #[error(transparent)]
    Gateway(#[from] GatewayError),
    #[error(transparent)]
    Unexpected(#[from] UnexpectedError),
}

pub type GatewayFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, AssistantGatewayError>> + Send + 'a>>;

pub trait AssistantGateway: Send + Sync {
    fn save<'a>(&'a self, assistant: &'a Assistant) -> GatewayFuture<'a, ()>;
    fn find_one_by_id<'a>(&'a self, id: &'a str) -> GatewayFuture<'a, Option<Assistant>>;
}
