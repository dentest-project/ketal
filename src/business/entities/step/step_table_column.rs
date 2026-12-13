use super::{FakeDataType, StepPartStrategy};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StepTableColumn {
    pub header: String,
    pub strategy: StepPartStrategy,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choices: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fake_data_type: Option<FakeDataType>,
}

impl StepTableColumn {
    pub(in crate::business::entities) fn default_content(&self) -> String {
        match (&self.strategy, &self.choices) {
            (StepPartStrategy::Choices, Some(choices)) => {
                choices.first().cloned().unwrap_or_default()
            }
            _ => String::new(),
        }
    }
}
