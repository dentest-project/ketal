use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct FillInlineParameterInput {
    pub feature_id: Uuid,
    pub scenario_step_id: Uuid,
    pub step_part_id: Uuid,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub fixture_id: Option<Uuid>,
}
