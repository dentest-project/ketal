use super::{FakeDataType, FixtureElement, StepPartStrategy, StepPartType};
use crate::business::services::FakeDataGenerator;
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepPart {
    pub(in crate::business::entities) id: Uuid,
    pub(in crate::business::entities) kind: StepPartType,
    pub(in crate::business::entities) content: String,
    pub(in crate::business::entities) strategy: Option<StepPartStrategy>,
    pub(in crate::business::entities) choices: Option<Vec<String>>,
    pub(in crate::business::entities) fake_data_type: Option<FakeDataType>,
    pub(in crate::business::entities) fixture_element: Option<FixtureElement>,
}

impl StepPart {
    pub(in crate::business::entities) fn lacks_kind_of_fake_data(&self) -> bool {
        self.strategy == Some(StepPartStrategy::FakeData) && self.fake_data_type.is_none()
    }

    pub(in crate::business::entities) fn default_content(
        &self,
        fake_data: &dyn FakeDataGenerator,
    ) -> String {
        match (&self.strategy, &self.choices, self.fake_data_type) {
            (Some(StepPartStrategy::Choices), Some(choices), _) => {
                choices.first().cloned().unwrap_or_default()
            }
            (Some(StepPartStrategy::FakeData), _, Some(kind)) => fake_data.generate(kind),
            _ => self.content.clone(),
        }
    }
}
