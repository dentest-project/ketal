use crate::business::entities::project::ProjectVisibility;
use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct ChangeProjectVisibilityInput {
    pub project_id: Uuid,
    pub visibility: ProjectVisibility,
}
