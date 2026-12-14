use super::{FakeDataType, FixtureElement};
use crate::business::services::FakeDataGenerator;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StepTableColumnStrategy {
    Free,
    Choices,
    FakeData,
    RowIndex,
    FixtureElement,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StepTableColumn {
    pub header: String,
    pub strategy: StepTableColumnStrategy,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choices: Option<Vec<String>>,
    #[serde(
        default,
        alias = "fake_data_type",
        skip_serializing_if = "Option::is_none"
    )]
    pub fake_data_type: Option<FakeDataType>,
    #[serde(
        default,
        alias = "fixture_element",
        skip_serializing_if = "Option::is_none"
    )]
    pub fixture_element: Option<FixtureElement>,
}

impl StepTableColumn {
    pub(in crate::business::entities) fn lacks_kind_of_fake_data(&self) -> bool {
        self.strategy == StepTableColumnStrategy::FakeData && self.fake_data_type.is_none()
    }

    pub(in crate::business::entities) fn default_content(
        &self,
        fake_data: &dyn FakeDataGenerator,
    ) -> String {
        match (&self.strategy, &self.choices, self.fake_data_type) {
            (StepTableColumnStrategy::Choices, Some(choices), _) => {
                choices.first().cloned().unwrap_or_default()
            }
            (StepTableColumnStrategy::RowIndex, _, _) => "1".to_owned(),
            (StepTableColumnStrategy::FakeData, _, Some(kind)) => fake_data.generate(kind),
            _ => String::new(),
        }
    }
}
