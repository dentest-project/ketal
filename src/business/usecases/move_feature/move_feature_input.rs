use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct MoveFeatureInput {
    pub feature_id: Uuid,
    pub folder_id: Uuid,
}
