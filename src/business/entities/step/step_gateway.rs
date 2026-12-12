#[cfg(test)]
pub mod in_memory_step_gateway;
pub mod sqlx_step_gateway;

#[cfg(test)]
pub use in_memory_step_gateway::InMemoryStepGateway;
pub use sqlx_step_gateway::SqlxStepGateway;

use super::Step;
use crate::business::{
    entities::project::Project,
    error::{GatewayError, UnexpectedError},
};
use std::{future::Future, pin::Pin};
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum StepGatewayError {
    #[error(transparent)]
    Gateway(#[from] GatewayError),
    #[error(transparent)]
    Unexpected(#[from] UnexpectedError),
}

pub type GatewayFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, StepGatewayError>> + Send + 'a>>;

pub trait StepGateway: Send + Sync {
    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<Step>>;
    fn find_by_project<'a>(&'a self, project: &'a Project) -> GatewayFuture<'a, Vec<Step>>;
    fn find_parts_used_in_scenarios<'a>(&'a self, step: &'a Step) -> GatewayFuture<'a, Vec<Uuid>>;
    fn save<'a>(&'a self, step: &'a Step) -> GatewayFuture<'a, ()>;
    fn delete<'a>(&'a self, step: &'a Step) -> GatewayFuture<'a, ()>;
}
