#[cfg(test)]
pub mod in_memory_path_gateway;
pub mod sqlx_path_gateway;

#[cfg(test)]
pub use in_memory_path_gateway::InMemoryPathGateway;
pub use sqlx_path_gateway::SqlxPathGateway;

use super::Path;
use crate::business::entities::{project::Project, project_user::ProjectUser};
use crate::business::error::{FolderAlreadyExistsError, GatewayError, UnexpectedError};
use std::{future::Future, pin::Pin};
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum PathGatewayError {
    #[error(transparent)]
    FolderAlreadyExists(#[from] FolderAlreadyExistsError),
    #[error(transparent)]
    Gateway(#[from] GatewayError),
    #[error(transparent)]
    Unexpected(#[from] UnexpectedError),
}

pub type GatewayFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, PathGatewayError>> + Send + 'a>>;

pub trait PathGateway: Send + Sync {
    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<Path>>;
    fn find_sub_folders<'a>(&'a self, folder: &'a Path) -> GatewayFuture<'a, Vec<Path>>;
    fn find_all_of_project<'a>(&'a self, project: &'a Project) -> GatewayFuture<'a, Vec<Path>>;
    fn find_all_of_project_of<'a>(
        &'a self,
        member: &'a ProjectUser,
    ) -> GatewayFuture<'a, Vec<Path>>;
    fn save<'a>(&'a self, folder: &'a Path) -> GatewayFuture<'a, ()>;
    fn delete<'a>(&'a self, folder: &'a Path) -> GatewayFuture<'a, ()>;
}
