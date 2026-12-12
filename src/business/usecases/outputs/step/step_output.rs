use super::StepPartOutput;
use crate::business::{
    entities::step::{StepExtraParamType, StepTableColumn, StepType},
    usecases::outputs::tag::TagOutput,
};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct StepOutput {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: StepType,
    pub extra_param_type: StepExtraParamType,
    pub extra_param_template: Option<Vec<StepTableColumn>>,
    pub parts: Vec<StepPartOutput>,
    pub tags: Vec<TagOutput>,
}
