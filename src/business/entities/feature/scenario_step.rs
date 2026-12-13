use super::StepParameter;
use crate::business::entities::step::Step;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StepAdverb {
    Given,
    When,
    Then,
    And,
    But,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScenarioStep {
    pub(super) id: Uuid,
    pub(super) adverb: StepAdverb,
    pub(super) step: Step,
    pub(super) parameters: Vec<StepParameter>,
}
