use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct WriteMultilineParameterInput {
    pub feature_id: Uuid,
    pub scenario_step_id: Uuid,
    pub content: String,
}
