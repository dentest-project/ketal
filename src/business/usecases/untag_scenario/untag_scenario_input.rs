use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct UntagScenarioInput {
    pub feature_id: Uuid,
    pub scenario_id: Uuid,
    pub tag_id: Uuid,
}
