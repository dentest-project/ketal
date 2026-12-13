use super::{FakeDataType, StepPartStrategy, StepPartType};
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepPart {
    pub(in crate::business::entities) id: Uuid,
    pub(in crate::business::entities) kind: StepPartType,
    pub(in crate::business::entities) content: String,
    pub(in crate::business::entities) strategy: Option<StepPartStrategy>,
    pub(in crate::business::entities) choices: Option<Vec<String>>,
    pub(in crate::business::entities) fake_data_type: Option<FakeDataType>,
}

impl StepPart {
    pub(in crate::business::entities) fn default_content(&self) -> String {
        match (&self.strategy, &self.choices) {
            (Some(StepPartStrategy::Choices), Some(choices)) => {
                choices.first().cloned().unwrap_or_default()
            }
            _ => self.content.clone(),
        }
    }
}
