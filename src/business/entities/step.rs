pub mod step_builder;
pub mod step_gateway;
pub mod step_presenter;

#[cfg(test)]
mod step_test_stub;

pub use step_builder::{StepBuilder, StepPartBuilder};

use super::{project::Project, tag::Tag};
use crate::business::error::StepPartUsedInScenariosError;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use uuid::Uuid;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StepType {
    Given,
    When,
    Then,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StepExtraParamType {
    None,
    Multiline,
    Table,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StepPartType {
    Sentence,
    Param,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StepPartStrategy {
    Free,
    Choices,
    FakeData,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FakeDataType {
    FirstName,
    LastName,
    FullName,
    JobTitle,
    Email,
    Phone,
    Number,
    Uuid,
    StreetAddress,
    City,
    ZipCode,
    Country,
    Latitude,
    Longitude,
    Url,
}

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepPart {
    pub(super) id: Uuid,
    kind: StepPartType,
    content: String,
    strategy: Option<StepPartStrategy>,
    choices: Option<Vec<String>>,
    fake_data_type: Option<FakeDataType>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub(super) id: Uuid,
    project: Project,
    kind: StepType,
    extra_param_type: StepExtraParamType,
    extra_param_template: Option<Vec<StepTableColumn>>,
    parts: Vec<StepPart>,
    tags: Vec<Tag>,
}

impl Step {
    pub(crate) fn rewrite(
        &mut self,
        parts: Vec<StepPart>,
        tags: Vec<Tag>,
        extra_param_template: Option<Vec<StepTableColumn>>,
        parts_used_in_scenarios: &[Uuid],
    ) -> Result<(), StepPartUsedInScenariosError> {
        let parts: Vec<StepPart> = parts
            .into_iter()
            .map(|part| self.keeping_identity_of(part))
            .collect();
        let removes_a_used_part = self.parts.iter().any(|existing| {
            parts_used_in_scenarios.contains(&existing.id)
                && !parts.iter().any(|part| part.id == existing.id)
        });
        if removes_a_used_part {
            return Err(StepPartUsedInScenariosError);
        }
        self.parts = parts;
        self.tags = tags;
        self.extra_param_template = extra_param_template;

        Ok(())
    }

    fn keeping_identity_of(&self, mut part: StepPart) -> StepPart {
        if !self.parts.iter().any(|existing| existing.id == part.id) {
            part.id = Uuid::new_v4();
        }

        part
    }

    pub(crate) fn compare_for_listing(&self, other: &Self) -> Ordering {
        self.kind
            .cmp(&other.kind)
            .then_with(|| self.sentence().cmp(&other.sentence()))
            .then_with(|| self.id.cmp(&other.id))
    }

    fn sentence(&self) -> String {
        self.parts
            .iter()
            .map(|part| part.content.as_str())
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
    }
}
