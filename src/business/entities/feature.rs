pub mod events;
pub mod feature_builder;
pub mod feature_event;
pub mod feature_event_builder;
pub mod feature_event_presenter;
pub mod feature_event_processor;
pub mod feature_fixture;
pub mod feature_fixture_element;
pub mod feature_fixture_table;
pub mod feature_gateway;
pub mod feature_issue;
pub mod feature_presenter;
pub mod feature_projection_builder;
pub mod feature_writing;
pub mod fixture_cell;
pub mod scenario;
pub mod scenario_step;
pub mod step_parameter;

#[cfg(test)]
mod feature_test_stub;

pub use feature_builder::FeatureBuilder;
pub use feature_event::FeatureEvent;
pub use feature_event_builder::FeatureEventBuilder;
pub use feature_event_processor::FeatureEventProcessor;
pub use feature_fixture::FeatureFixture;
pub use feature_fixture_element::FeatureFixtureElement;
pub use feature_fixture_table::FeatureFixtureTable;
pub use feature_issue::FeatureIssue;
pub use feature_projection_builder::{FeatureProjectionBuilder, FeatureProjectionContext};
pub use feature_writing::FeatureWriting;
pub use fixture_cell::FixtureCell;
pub use scenario::{Scenario, ScenarioType};
pub use scenario_step::{ScenarioStep, StepAdverb};
pub use step_parameter::StepParameter;

use super::{
    path::Path,
    step::{FixtureElement, Step},
    tag::Tag,
};
use crate::business::error::{
    FeatureAlreadyExistsError, FeatureCannotCopyItsOwnBackgroundError, FeatureHasNoBackgroundError,
    FeatureNotDraftError, IssueNotFoundError, ScenarioNotFoundError, ScenarioStepNotFoundError,
    UnexpectedError,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

const DEFAULT_DESCRIPTION: &str = "As an <actor>\nI want to <action>\nSo that <consequence>";

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FeatureStatus {
    Draft,
    ReadyToDev,
    Live,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Feature {
    pub(super) id: Uuid,
    pub(super) folder: Path,
    title: String,
    slug: String,
    description: String,
    status: FeatureStatus,
    tags: Vec<Tag>,
    issues: Vec<FeatureIssue>,
    scenarios: Vec<Scenario>,
    fixtures: Vec<FeatureFixture>,
}

impl Feature {
    pub(crate) fn parts_of_step_used_in(features: &[Feature], step: &Step) -> Vec<Uuid> {
        features
            .iter()
            .flat_map(|feature| &feature.scenarios)
            .flat_map(|scenario| &scenario.steps)
            .filter(|scenario_step| scenario_step.step.id == step.id)
            .flat_map(|scenario_step| &scenario_step.parameters)
            .filter_map(StepParameter::step_part_id)
            .collect()
    }

    pub(crate) fn with_background_among(features: &[Feature]) -> Vec<Feature> {
        features
            .iter()
            .filter(|feature| feature.scenarios.iter().any(|scenario| scenario.background))
            .cloned()
            .collect()
    }

    pub(crate) fn pullable_among(features: &[Feature]) -> Vec<Feature> {
        let mut pullable: Vec<Feature> = features
            .iter()
            .filter(|feature| feature.status != FeatureStatus::Draft)
            .cloned()
            .collect();
        pullable.sort_by_key(Feature::display_path);

        pullable
    }

    pub(crate) fn written_as(&self, writing: &FeatureWriting) -> String {
        writing.write(self)
    }

    pub(super) fn display_path(&self) -> String {
        let folders: Vec<&str> = self
            .folder
            .lineage()
            .map(|folder| folder.path.as_str())
            .collect();
        let mut parts: Vec<&str> = folders.into_iter().rev().collect();
        parts.push(&self.title);

        parts.join(" / ")
    }

    pub(super) fn file_path(&self) -> String {
        let folders: Vec<&str> = self
            .folder
            .lineage()
            .filter(|folder| folder.parent.is_some())
            .map(|folder| folder.slug.as_str())
            .collect();
        let mut parts: Vec<&str> = folders.into_iter().rev().collect();
        parts.push(&self.slug);

        format!("/{}.feature", parts.join("/"))
    }

    pub(crate) fn ensure_is_unique_among(
        &self,
        features: &[Feature],
    ) -> Result<(), FeatureAlreadyExistsError> {
        self.ensure_slug_is_free_among(&self.slug, features)
    }

    pub(crate) fn ensure_title_is_free_among(
        &self,
        title: &str,
        features: &[Feature],
    ) -> Result<(), FeatureAlreadyExistsError> {
        self.ensure_slug_is_free_among(&Self::slug_of(title), features)
    }

    fn ensure_slug_is_free_among(
        &self,
        slug: &str,
        features: &[Feature],
    ) -> Result<(), FeatureAlreadyExistsError> {
        if features
            .iter()
            .any(|feature| feature.id != self.id && feature.slug == slug)
        {
            Err(FeatureAlreadyExistsError)
        } else {
            Ok(())
        }
    }

    pub(crate) fn ensure_is_draft(&self) -> Result<(), FeatureNotDraftError> {
        if self.status == FeatureStatus::Draft {
            Ok(())
        } else {
            Err(FeatureNotDraftError)
        }
    }

    pub(crate) fn issue(&self, id: Uuid) -> Result<FeatureIssue, IssueNotFoundError> {
        self.issues
            .iter()
            .find(|issue| issue.id == id)
            .cloned()
            .ok_or(IssueNotFoundError)
    }

    pub(crate) fn scenario(&self, id: Uuid) -> Result<Scenario, ScenarioNotFoundError> {
        self.scenarios
            .iter()
            .find(|scenario| scenario.id == id)
            .cloned()
            .ok_or(ScenarioNotFoundError)
    }

    pub(crate) fn scenario_step(
        &self,
        id: Uuid,
    ) -> Result<ScenarioStep, ScenarioStepNotFoundError> {
        self.scenarios
            .iter()
            .flat_map(|scenario| scenario.steps.iter())
            .find(|scenario_step| scenario_step.id == id)
            .cloned()
            .ok_or(ScenarioStepNotFoundError)
    }

    pub(crate) fn ensure_is_not(
        &self,
        source: &Feature,
    ) -> Result<(), FeatureCannotCopyItsOwnBackgroundError> {
        if self.id == source.id {
            Err(FeatureCannotCopyItsOwnBackgroundError)
        } else {
            Ok(())
        }
    }

    pub(crate) fn background(&self) -> Result<Scenario, FeatureHasNoBackgroundError> {
        self.scenarios
            .iter()
            .find(|scenario| scenario.background)
            .cloned()
            .ok_or(FeatureHasNoBackgroundError)
    }

    pub(super) fn fixture_tables(&self) -> Vec<FeatureFixtureTable<'_>> {
        FeatureFixtureTable::grouping(&self.fixtures)
    }

    fn fixture_value(&self, fixture_id: Uuid, element: Option<FixtureElement>) -> Option<String> {
        value_among(&self.fixtures, fixture_id, element)
    }

    fn follow_fixtures(&mut self) {
        let Feature {
            fixtures,
            scenarios,
            ..
        } = self;
        for scenario_step in scenarios
            .iter_mut()
            .flat_map(|scenario| scenario.steps.iter_mut())
        {
            let step = &scenario_step.step;
            for parameter in &mut scenario_step.parameters {
                match parameter {
                    StepParameter::Inline {
                        step_part_id,
                        content,
                        fixture_id,
                        ..
                    } => {
                        let followed = fixture_id.and_then(|linked| {
                            value_among(fixtures, linked, step.fixture_element_of(*step_part_id))
                        });
                        match followed {
                            Some(value) => *content = value,
                            None => *fixture_id = None,
                        }
                    }
                    StepParameter::Table {
                        content,
                        fixture_cells,
                        ..
                    } => fixture_cells.retain(|cell| {
                        let element = content
                            .first()
                            .and_then(|headers| headers.get(cell.column))
                            .and_then(|header| step.fixture_element_of_column_headed(header));
                        let followed = value_among(fixtures, cell.fixture_id, element);
                        let shown = content
                            .get_mut(cell.row)
                            .and_then(|row| row.get_mut(cell.column));
                        match (followed, shown) {
                            (Some(value), Some(shown)) => {
                                *shown = value;
                                true
                            }
                            _ => false,
                        }
                    }),
                    StepParameter::Multiline { .. } => {}
                }
            }
        }
    }

    fn scenario_mut(&mut self, id: Uuid) -> Result<&mut Scenario, UnexpectedError> {
        self.scenarios
            .iter_mut()
            .find(|scenario| scenario.id == id)
            .ok_or(UnexpectedError)
    }

    fn scenario_step_mut(&mut self, id: Uuid) -> Option<&mut ScenarioStep> {
        self.scenarios
            .iter_mut()
            .flat_map(|scenario| scenario.steps.iter_mut())
            .find(|scenario_step| scenario_step.id == id)
    }

    fn position_of(&self, scenario: &Scenario) -> Option<usize> {
        self.scenarios
            .iter()
            .position(|existing| existing.id == scenario.id)
    }

    fn slug_of(title: &str) -> String {
        slug::slugify(title).chars().take(255).collect()
    }
}

fn value_among(
    fixtures: &[FeatureFixture],
    fixture_id: Uuid,
    element: Option<FixtureElement>,
) -> Option<String> {
    let element = element?;

    fixtures
        .iter()
        .find(|fixture| fixture.id == fixture_id)?
        .value_of(&element)
        .map(str::to_owned)
}
