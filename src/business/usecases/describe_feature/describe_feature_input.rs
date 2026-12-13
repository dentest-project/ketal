use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct DescribeFeatureInput {
    pub feature_id: Uuid,
    #[validate(length(max = 1024))]
    pub description: String,
}
