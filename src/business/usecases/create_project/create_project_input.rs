use crate::business::entities::project::ProjectVisibility;
use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct CreateProjectInput {
    #[transform(trim)]
    #[validate(length(min = 1, max = 255))]
    pub title: String,
    pub visibility: ProjectVisibility,
    #[serde(default)]
    #[transform(trim)]
    #[validate(length(max = 1024))]
    pub description: String,
    #[serde(default)]
    pub organization_id: Option<Uuid>,
}
