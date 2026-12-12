use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct CreateTagInput {
    pub project_id: Uuid,
    #[transform(trim)]
    #[validate(length(min = 1, max = 50))]
    pub name: String,
    #[transform(trim)]
    #[validate(length(min = 1, max = 7))]
    pub color: String,
}
