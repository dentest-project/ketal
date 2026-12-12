use crate::business::{
    entities::step::{StepExtraParamType, StepTableColumn, StepType},
    usecases::inputs::StepPartInput,
};
use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct CreateStepInput {
    pub project_id: Uuid,
    #[serde(rename = "type")]
    pub kind: StepType,
    pub extra_param_type: StepExtraParamType,
    #[validate(each(nested))]
    pub parts: Vec<StepPartInput>,
    pub tag_ids: Vec<Uuid>,
    #[serde(default)]
    pub extra_param_template: Option<Vec<StepTableColumn>>,
}
