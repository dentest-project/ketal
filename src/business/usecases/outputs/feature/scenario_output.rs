use super::{ExampleOutput, ScenarioStepOutput};
use crate::business::{entities::feature::ScenarioType, usecases::outputs::tag::TagOutput};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ScenarioOutput {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: ScenarioType,
    pub title: String,
    pub steps: Vec<ScenarioStepOutput>,
    pub examples: Vec<ExampleOutput>,
    pub tags: Vec<TagOutput>,
}
