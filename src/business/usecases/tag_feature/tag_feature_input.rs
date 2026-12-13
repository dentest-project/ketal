use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct TagFeatureInput {
    pub feature_id: Uuid,
    pub tag_id: Uuid,
}
