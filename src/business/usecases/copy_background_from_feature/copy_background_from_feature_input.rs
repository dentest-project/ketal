use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct CopyBackgroundFromFeatureInput {
    pub feature_id: Uuid,
    pub background_id: Uuid,
    pub source_feature_id: Uuid,
}
