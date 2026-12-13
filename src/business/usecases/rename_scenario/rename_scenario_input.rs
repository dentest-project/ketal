use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct RenameScenarioInput {
    pub feature_id: Uuid,
    pub scenario_id: Uuid,
    #[transform(trim)]
    #[validate(length(max = 255))]
    pub title: String,
}
