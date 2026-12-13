use super::StepParameterOutput;
use crate::business::{entities::feature::StepAdverb, usecases::outputs::step::StepOutput};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ScenarioStepOutput {
    pub id: String,
    pub adverb: StepAdverb,
    pub step: StepOutput,
    pub params: Vec<StepParameterOutput>,
}
