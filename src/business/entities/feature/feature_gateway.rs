#[cfg(test)]
pub mod in_memory_feature_gateway;
pub mod sqlx_feature_gateway;

#[cfg(test)]
pub use in_memory_feature_gateway::InMemoryFeatureGateway;
pub use sqlx_feature_gateway::SqlxFeatureGateway;

use super::{Feature, FeatureEvent};
use crate::business::entities::project_user::ProjectUser;
use crate::business::{
    entities::{
        domain_entity::domain_entity_gateway::DomainEntityGatewayError,
        domain_fixture::domain_fixture_gateway::DomainFixtureGatewayError,
        path::{Path, path_gateway::PathGatewayError},
        project::{Project, project_gateway::ProjectGatewayError},
        step::{Step, step_gateway::StepGatewayError},
        tag::tag_gateway::TagGatewayError,
    },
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

impl From<PathGatewayError> for FeatureGatewayError {
    fn from(error: PathGatewayError) -> Self {
        match error {
            PathGatewayError::FolderAlreadyExists(_) => UnexpectedError.into(),
            PathGatewayError::Gateway(error) => error.into(),
            PathGatewayError::Unexpected(error) => error.into(),
        }
    }
}

impl From<ProjectGatewayError> for FeatureGatewayError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}

impl From<DomainEntityGatewayError> for FeatureGatewayError {
    fn from(error: DomainEntityGatewayError) -> Self {
        match error {
            DomainEntityGatewayError::DomainEntityAlreadyExists(_) => UnexpectedError.into(),
            DomainEntityGatewayError::Gateway(error) => error.into(),
            DomainEntityGatewayError::Unexpected(error) => error.into(),
        }
    }
}

impl From<DomainFixtureGatewayError> for FeatureGatewayError {
    fn from(error: DomainFixtureGatewayError) -> Self {
        match error {
            DomainFixtureGatewayError::DomainFixtureAlreadyExists(_) => UnexpectedError.into(),
            DomainFixtureGatewayError::Gateway(error) => error.into(),
            DomainFixtureGatewayError::Unexpected(error) => error.into(),
        }
    }
}

impl From<StepGatewayError> for FeatureGatewayError {
    fn from(error: StepGatewayError) -> Self {
        match error {
            StepGatewayError::Gateway(error) => error.into(),
            StepGatewayError::Unexpected(error) => error.into(),
        }
    }
}

impl From<TagGatewayError> for FeatureGatewayError {
    fn from(error: TagGatewayError) -> Self {
        match error {
            TagGatewayError::Gateway(error) => error.into(),
            TagGatewayError::Unexpected(error) => error.into(),
        }
    }
}

pub type GatewayFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, FeatureGatewayError>> + Send + 'a>>;

pub trait FeatureGateway: Send + Sync {
    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<Feature>>;
    fn find_by_folder<'a>(&'a self, folder: &'a Path) -> GatewayFuture<'a, Vec<Feature>>;
    fn find_in_folder_of<'a>(&'a self, feature: &'a Feature) -> GatewayFuture<'a, Vec<Feature>>;
    fn find_by_project_of<'a>(&'a self, member: &'a ProjectUser)
    -> GatewayFuture<'a, Vec<Feature>>;
    fn find_by_project<'a>(&'a self, project: &'a Project) -> GatewayFuture<'a, Vec<Feature>>;
    fn find_using_step<'a>(&'a self, step: &'a Step) -> GatewayFuture<'a, Vec<Feature>>;
    fn save<'a>(&'a self, feature: &'a Feature) -> GatewayFuture<'a, ()>;
    fn record<'a>(&'a self, event: &'a FeatureEvent) -> GatewayFuture<'a, ()>;
    fn find_history_of<'a>(&'a self, feature: &'a Feature) -> GatewayFuture<'a, Vec<FeatureEvent>>;
    fn delete<'a>(&'a self, feature: &'a Feature) -> GatewayFuture<'a, ()>;
}
