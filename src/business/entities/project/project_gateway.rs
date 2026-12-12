#[cfg(test)]
pub mod in_memory_project_gateway;
pub mod sqlx_project_gateway;

#[cfg(test)]
pub use in_memory_project_gateway::InMemoryProjectGateway;
pub use sqlx_project_gateway::SqlxProjectGateway;

use super::Project;
use crate::business::{
    entities::{
        domain_entity::DomainEntity, domain_fixture::DomainFixture, feature::Feature,
        organization::Organization, path::Path, path::path_gateway::PathGatewayError, step::Step,
        user::User,
    },
    error::{GatewayError, ProjectAlreadyExistsError, UnexpectedError},
};
use std::{future::Future, pin::Pin};
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum ProjectGatewayError {
    #[error(transparent)]
    ProjectAlreadyExists(#[from] ProjectAlreadyExistsError),
    #[error(transparent)]
    Gateway(#[from] GatewayError),
    #[error(transparent)]
    Unexpected(#[from] UnexpectedError),
}

impl From<PathGatewayError> for ProjectGatewayError {
    fn from(error: PathGatewayError) -> Self {
        match error {
            PathGatewayError::FolderAlreadyExists(_) => UnexpectedError.into(),
            PathGatewayError::Gateway(error) => error.into(),
            PathGatewayError::Unexpected(error) => error.into(),
        }
    }
}

pub type GatewayFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, ProjectGatewayError>> + Send + 'a>>;

pub trait ProjectGateway: Send + Sync {
    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<Project>>;
    fn find_one_by_slugs<'a>(
        &'a self,
        project_slug: &'a str,
        organization_slug: Option<&'a str>,
    ) -> GatewayFuture<'a, Option<Project>>;
    fn find_one_by_folder<'a>(&'a self, folder: &'a Path) -> GatewayFuture<'a, Option<Project>>;
    fn find_one_by_step<'a>(&'a self, step: &'a Step) -> GatewayFuture<'a, Option<Project>>;
    fn find_one_by_domain_entity<'a>(
        &'a self,
        entity: &'a DomainEntity,
    ) -> GatewayFuture<'a, Option<Project>>;
    fn find_one_by_fixture<'a>(
        &'a self,
        fixture: &'a DomainFixture,
    ) -> GatewayFuture<'a, Option<Project>>;
    fn find_one_by_feature<'a>(
        &'a self,
        feature: &'a Feature,
    ) -> GatewayFuture<'a, Option<Project>>;
    fn find_by_user_without_organization<'a>(
        &'a self,
        user: &'a User,
    ) -> GatewayFuture<'a, Vec<Project>>;
    fn find_by_member<'a>(&'a self, user: &'a User) -> GatewayFuture<'a, Vec<Project>>;
    fn find_by_organization<'a>(
        &'a self,
        organization: &'a Organization,
    ) -> GatewayFuture<'a, Vec<Project>>;
    fn save<'a>(&'a self, project: &'a Project) -> GatewayFuture<'a, ()>;
    fn delete<'a>(&'a self, project: &'a Project) -> GatewayFuture<'a, ()>;
}
