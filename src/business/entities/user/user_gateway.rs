#[cfg(test)]
pub mod in_memory_user_gateway;
pub mod sqlx_user_gateway;

#[cfg(test)]
pub use in_memory_user_gateway::InMemoryUserGateway;
pub use sqlx_user_gateway::SqlxUserGateway;

use super::User;
use crate::business::{
    entities::organization::Organization,
    error::{GatewayError, UnexpectedError},
};
use std::{future::Future, pin::Pin};
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum UserGatewayError {
    #[error(transparent)]
    Gateway(#[from] GatewayError),
    #[error(transparent)]
    Unexpected(#[from] UnexpectedError),
}

pub type GatewayResult<T> = Result<T, UserGatewayError>;
pub type GatewayFuture<'a, T> = Pin<Box<dyn Future<Output = GatewayResult<T>> + Send + 'a>>;

pub trait UserGateway: Send + Sync {
    fn save<'a>(&'a self, user: &'a User) -> GatewayFuture<'a, ()>;
    fn delete<'a>(&'a self, user: &'a User) -> GatewayFuture<'a, ()>;
    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<User>>;
    fn find_one_by_username<'a>(&'a self, username: &'a str) -> GatewayFuture<'a, Option<User>>;
    fn find_one_by_email_or_username<'a>(
        &'a self,
        email: &'a str,
        username: &'a str,
    ) -> GatewayFuture<'a, Option<User>>;
    fn find_one_by_email_or_username_excluding_user<'a>(
        &'a self,
        email: &'a str,
        username: &'a str,
        excluded_user: &'a User,
    ) -> GatewayFuture<'a, Option<User>>;
    fn find_one_by_reset_password_code<'a>(
        &'a self,
        reset_password_code: &'a str,
    ) -> GatewayFuture<'a, Option<User>>;
    fn find_by_username_containing<'a>(&'a self, text: &'a str) -> GatewayFuture<'a, Vec<User>>;
    fn find_members_of_organization_by_username_containing<'a>(
        &'a self,
        organization: &'a Organization,
        text: &'a str,
    ) -> GatewayFuture<'a, Vec<User>>;
}
