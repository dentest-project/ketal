use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct DescribeProjectInput {
    pub project_id: Uuid,
    #[transform(trim)]
    #[validate(length(max = 1024))]
    pub description: String,
}
