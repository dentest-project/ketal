#[cfg(test)]
pub mod in_memory_access_token_gateway;
pub mod sqlx_access_token_gateway;

#[cfg(test)]
pub use in_memory_access_token_gateway::InMemoryAccessTokenGateway;
pub use sqlx_access_token_gateway::SqlxAccessTokenGateway;

use super::AccessToken;
use crate::business::{
    entities::user::User,
    error::{GatewayError, UnexpectedError},
};
use std::{future::Future, pin::Pin};
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum AccessTokenGatewayError {
    #[error(transparent)]
    Gateway(#[from] GatewayError),
    #[error(transparent)]
    Unexpected(#[from] UnexpectedError),
}

pub type GatewayFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, AccessTokenGatewayError>> + Send + 'a>>;

pub trait AccessTokenGateway: Send + Sync {
    fn save<'a>(&'a self, access_token: &'a AccessToken) -> GatewayFuture<'a, ()>;
    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<AccessToken>>;
    fn find_one_by_secret<'a>(&'a self, secret: &'a str) -> GatewayFuture<'a, Option<AccessToken>>;
    fn find_by_user<'a>(&'a self, user: &'a User) -> GatewayFuture<'a, Vec<AccessToken>>;
    fn delete<'a>(&'a self, access_token: &'a AccessToken) -> GatewayFuture<'a, ()>;
}
