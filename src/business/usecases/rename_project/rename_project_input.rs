use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct RenameProjectInput {
    pub project_id: Uuid,
    #[transform(trim)]
    #[validate(length(min = 1, max = 255))]
    pub title: String,
}
