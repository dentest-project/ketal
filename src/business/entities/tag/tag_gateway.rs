#[cfg(test)]
pub mod in_memory_tag_gateway;
pub mod sqlx_tag_gateway;

#[cfg(test)]
pub use in_memory_tag_gateway::InMemoryTagGateway;
pub use sqlx_tag_gateway::SqlxTagGateway;

use super::Tag;
use crate::business::{
    entities::project::Project,
    error::{GatewayError, UnexpectedError},
};
use std::{future::Future, pin::Pin};

#[derive(Debug, thiserror::Error)]
pub enum TagGatewayError {
    #[error(transparent)]
    Gateway(#[from] GatewayError),
    #[error(transparent)]
    Unexpected(#[from] UnexpectedError),
}

pub type GatewayFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, TagGatewayError>> + Send + 'a>>;

pub trait TagGateway: Send + Sync {
    fn find_by_project<'a>(&'a self, project: &'a Project) -> GatewayFuture<'a, Vec<Tag>>;
    fn save<'a>(&'a self, tag: &'a Tag) -> GatewayFuture<'a, ()>;
}
