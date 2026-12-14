use crate::business::entities::step::{
    FakeDataType, FixtureElement, StepPartStrategy, StepPartType,
};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct StepPartOutput {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: StepPartType,
    pub content: String,
    pub priority: usize,
    pub strategy: Option<StepPartStrategy>,
    pub choices: Option<Vec<String>>,
    pub fake_data_type: Option<FakeDataType>,
    pub fixture_element: Option<FixtureElement>,
}
