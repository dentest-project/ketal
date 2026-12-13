use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct RemoveStepFromScenarioInput {
    pub feature_id: Uuid,
    pub scenario_step_id: Uuid,
}
