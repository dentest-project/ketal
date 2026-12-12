#[cfg(test)]
pub mod in_memory_domain_entity_gateway;
pub mod sqlx_domain_entity_gateway;

#[cfg(test)]
pub use in_memory_domain_entity_gateway::InMemoryDomainEntityGateway;
pub use sqlx_domain_entity_gateway::SqlxDomainEntityGateway;

use super::DomainEntity;
use crate::business::{
    entities::project::Project,
    error::{DomainEntityAlreadyExistsError, GatewayError, UnexpectedError},
};
use std::{future::Future, pin::Pin};
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum DomainEntityGatewayError {
    #[error(transparent)]
    DomainEntityAlreadyExists(#[from] DomainEntityAlreadyExistsError),
    #[error(transparent)]
    Gateway(#[from] GatewayError),
    #[error(transparent)]
    Unexpected(#[from] UnexpectedError),
}

pub type GatewayFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, DomainEntityGatewayError>> + Send + 'a>>;

pub trait DomainEntityGateway: Send + Sync {
    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<DomainEntity>>;
    fn find_by_project<'a>(&'a self, project: &'a Project) -> GatewayFuture<'a, Vec<DomainEntity>>;
    fn save<'a>(&'a self, entity: &'a DomainEntity) -> GatewayFuture<'a, ()>;
    fn delete<'a>(&'a self, entity: &'a DomainEntity) -> GatewayFuture<'a, ()>;
}
