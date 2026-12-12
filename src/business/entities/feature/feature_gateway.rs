#[cfg(test)]
pub mod in_memory_feature_gateway;
pub mod sqlx_feature_gateway;

#[cfg(test)]
pub use in_memory_feature_gateway::InMemoryFeatureGateway;
pub use sqlx_feature_gateway::SqlxFeatureGateway;

use super::Feature;
use crate::business::{
    entities::path::Path,
    error::{FeatureAlreadyExistsError, GatewayError, UnexpectedError},
};
use std::{future::Future, pin::Pin};
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum FeatureGatewayError {
    #[error(transparent)]
    FeatureAlreadyExists(#[from] FeatureAlreadyExistsError),
    #[error(transparent)]
    Gateway(#[from] GatewayError),
    #[error(transparent)]
    Unexpected(#[from] UnexpectedError),
}

pub type GatewayFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, FeatureGatewayError>> + Send + 'a>>;

pub trait FeatureGateway: Send + Sync {
    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<Feature>>;
    fn find_by_folder<'a>(&'a self, folder: &'a Path) -> GatewayFuture<'a, Vec<Feature>>;
    fn save<'a>(&'a self, feature: &'a Feature) -> GatewayFuture<'a, ()>;
    fn delete<'a>(&'a self, feature: &'a Feature) -> GatewayFuture<'a, ()>;
}
