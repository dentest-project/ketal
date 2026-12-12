#[cfg(test)]
pub mod in_memory_domain_fixture_gateway;
pub mod sqlx_domain_fixture_gateway;

#[cfg(test)]
pub use in_memory_domain_fixture_gateway::InMemoryDomainFixtureGateway;
pub use sqlx_domain_fixture_gateway::SqlxDomainFixtureGateway;

use super::DomainFixture;
use crate::business::{
    entities::project::Project,
    error::{DomainFixtureAlreadyExistsError, GatewayError, UnexpectedError},
};
use std::{future::Future, pin::Pin};
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum DomainFixtureGatewayError {
    #[error(transparent)]
    DomainFixtureAlreadyExists(#[from] DomainFixtureAlreadyExistsError),
    #[error(transparent)]
    Gateway(#[from] GatewayError),
    #[error(transparent)]
    Unexpected(#[from] UnexpectedError),
}

pub type GatewayFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, DomainFixtureGatewayError>> + Send + 'a>>;

pub trait DomainFixtureGateway: Send + Sync {
    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<DomainFixture>>;
    fn find_by_project<'a>(&'a self, project: &'a Project)
    -> GatewayFuture<'a, Vec<DomainFixture>>;
    fn save<'a>(&'a self, fixture: &'a DomainFixture) -> GatewayFuture<'a, ()>;
    fn delete<'a>(&'a self, fixture: &'a DomainFixture) -> GatewayFuture<'a, ()>;
}
