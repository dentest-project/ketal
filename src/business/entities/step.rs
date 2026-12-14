pub mod step_builder;
pub mod step_gateway;
pub mod step_presenter;

#[cfg(test)]
mod step_test_stub;

pub use step_builder::{StepBuilder, StepPartBuilder};

pub mod fixture_element;
pub mod step_part;
pub mod step_table_column;
pub use fixture_element::FixtureElement;
pub use step_part::StepPart;
pub use step_table_column::{StepTableColumn, StepTableColumnStrategy};

use super::{
    domain_entity::DomainEntity,
    feature::{StepAdverb, StepParameter},
    project::Project,
    tag::Tag,
};
use crate::business::{
    error::{
        FakeDataWithoutKindError, FixtureElementNotFoundError, StepNotFoundError,
        StepPartUsedInScenariosError,
    },
    services::FakeDataGenerator,
};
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
    FixtureElement,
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub(super) id: Uuid,
    project: Project,
    kind: StepType,
    pub(in crate::business::entities) extra_param_type: StepExtraParamType,
    pub(in crate::business::entities) extra_param_template: Option<Vec<StepTableColumn>>,
    pub(in crate::business::entities) parts: Vec<StepPart>,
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

    pub(crate) fn ensure_fake_data_has_a_kind(&self) -> Result<(), FakeDataWithoutKindError> {
        let part_lacks_kind = self.parts.iter().any(StepPart::lacks_kind_of_fake_data);
        let column_lacks_kind = self
            .extra_param_template
            .iter()
            .flatten()
            .any(StepTableColumn::lacks_kind_of_fake_data);
        if part_lacks_kind || column_lacks_kind {
            return Err(FakeDataWithoutKindError);
        }

        Ok(())
    }

    pub(crate) fn ensure_fixture_elements_exist_among(
        &self,
        entities: &[DomainEntity],
    ) -> Result<(), FixtureElementNotFoundError> {
        let elements = self
            .parts
            .iter()
            .filter(|part| part.strategy == Some(StepPartStrategy::FixtureElement))
            .map(|part| part.fixture_element)
            .chain(
                self.extra_param_template
                    .iter()
                    .flatten()
                    .filter(|column| column.strategy == StepTableColumnStrategy::FixtureElement)
                    .map(|column| column.fixture_element),
            );
        for element in elements {
            let exists = element.is_some_and(|element| {
                entities.iter().any(|entity| {
                    entity.belongs_to(&self.project) && entity.holds(&element, entities)
                })
            });
            if !exists {
                return Err(FixtureElementNotFoundError);
            }
        }

        Ok(())
    }

    fn keeping_identity_of(&self, mut part: StepPart) -> StepPart {
        if !self.parts.iter().any(|existing| existing.id == part.id) {
            part.id = Uuid::new_v4();
        }

        part
    }

    pub(in crate::business::entities) fn fixture_element_of(
        &self,
        part_id: Uuid,
    ) -> Option<FixtureElement> {
        self.parts
            .iter()
            .find(|part| part.id == part_id)
            .filter(|part| part.strategy == Some(StepPartStrategy::FixtureElement))
            .and_then(|part| part.fixture_element)
    }

    pub(in crate::business::entities) fn fixture_element_of_column_headed(
        &self,
        header: &str,
    ) -> Option<FixtureElement> {
        self.extra_param_template
            .as_ref()
            .and_then(|columns| columns.iter().find(|column| column.header == header))
            .filter(|column| column.strategy == StepTableColumnStrategy::FixtureElement)
            .and_then(|column| column.fixture_element)
    }

    pub(crate) fn chosen_among(available: &[Step], id: Uuid) -> Result<Step, StepNotFoundError> {
        available
            .iter()
            .find(|step| step.id == id)
            .cloned()
            .ok_or(StepNotFoundError)
    }

    pub(crate) fn opening_adverb(&self) -> StepAdverb {
        match self.kind {
            StepType::Given => StepAdverb::Given,
            StepType::When => StepAdverb::When,
            StepType::Then => StepAdverb::Then,
        }
    }

    pub(crate) fn default_parameters(
        &self,
        fake_data: &dyn FakeDataGenerator,
    ) -> Vec<StepParameter> {
        let mut parameters: Vec<StepParameter> = self
            .parts
            .iter()
            .filter(|part| part.kind == StepPartType::Param)
            .map(|part| StepParameter::Inline {
                id: Uuid::new_v4(),
                step_part_id: part.id,
                content: part.default_content(fake_data),
                fixture_id: None,
            })
            .collect();
        match self.extra_param_type {
            StepExtraParamType::None => {}
            StepExtraParamType::Multiline => parameters.push(StepParameter::Multiline {
                id: Uuid::new_v4(),
                content: String::new(),
            }),
            StepExtraParamType::Table => parameters.push(self.default_table(fake_data)),
        }

        parameters
    }

    fn default_table(&self, fake_data: &dyn FakeDataGenerator) -> StepParameter {
        let content = match &self.extra_param_template {
            Some(columns) => vec![
                columns.iter().map(|column| column.header.clone()).collect(),
                columns
                    .iter()
                    .map(|column| column.default_content(fake_data))
                    .collect(),
            ],
            None => vec![vec![String::new(); 2]; 2],
        };

        StepParameter::Table {
            id: Uuid::new_v4(),
            content,
            header_row: self.extra_param_template.is_some(),
            header_column: false,
            fixture_cells: Vec::new(),
        }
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
