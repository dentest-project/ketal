#[cfg(test)]
pub mod in_memory_project_user_gateway;
pub mod sqlx_project_user_gateway;

#[cfg(test)]
pub use in_memory_project_user_gateway::InMemoryProjectUserGateway;
pub use sqlx_project_user_gateway::SqlxProjectUserGateway;

use super::ProjectUser;
use crate::business::{
    entities::{project::Project, user::User},
    error::{GatewayError, UnexpectedError, UserAlreadyPartOfProjectError},
};
use std::{future::Future, pin::Pin};

#[derive(Debug, thiserror::Error)]
pub enum ProjectUserGatewayError {
    #[error(transparent)]
    UserAlreadyPartOfProject(#[from] UserAlreadyPartOfProjectError),
    #[error(transparent)]
    Gateway(#[from] GatewayError),
    #[error(transparent)]
    Unexpected(#[from] UnexpectedError),
}

pub type GatewayFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, ProjectUserGatewayError>> + Send + 'a>>;

pub trait ProjectUserGateway: Send + Sync {
    fn find_one_by_project_and_user<'a>(
        &'a self,
        project: &'a Project,
        user: &'a User,
    ) -> GatewayFuture<'a, Option<ProjectUser>>;
    fn find_one_by_pull_token<'a>(
        &'a self,
        pull_token: &'a str,
    ) -> GatewayFuture<'a, Option<ProjectUser>>;
    fn find_by_project<'a>(&'a self, project: &'a Project) -> GatewayFuture<'a, Vec<ProjectUser>>;
    fn find_by_user<'a>(&'a self, user: &'a User) -> GatewayFuture<'a, Vec<ProjectUser>>;
    fn save<'a>(&'a self, project_user: &'a ProjectUser) -> GatewayFuture<'a, ()>;
    fn update<'a>(&'a self, project_user: &'a ProjectUser) -> GatewayFuture<'a, ()>;
    fn delete<'a>(&'a self, project_user: &'a ProjectUser) -> GatewayFuture<'a, ()>;
}
