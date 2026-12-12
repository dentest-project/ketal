use crate::business::{entities::step::StepTableColumn, usecases::inputs::StepPartInput};
use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct RewriteStepInput {
    pub step_id: Uuid,
    #[validate(each(nested))]
    pub parts: Vec<StepPartInput>,
    pub tag_ids: Vec<Uuid>,
    #[serde(default)]
    pub extra_param_template: Option<Vec<StepTableColumn>>,
}
