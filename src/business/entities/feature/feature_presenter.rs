use super::{
    Feature, FeatureFixtureTable, FeatureIssue, FeatureWriting, Scenario, ScenarioStep,
    StepParameter,
};
use crate::business::usecases::outputs::{
    domain_entity::DomainEntitySummaryOutput,
    feature::{
        ExampleOutput, FeatureDetailedOutput, FeatureFixtureColumnOutput, FeatureFixtureOutput,
        FeatureFixtureTableOutput, FeatureIssueOutput, FeatureOverviewOutput, FeatureSummaryOutput,
        PulledFeatureOutput, ScenarioOutput, ScenarioStepOutput, StepParameterOutput,
        StepPartReferenceOutput,
    },
    tag::TagOutput,
};

impl From<&Feature> for FeatureSummaryOutput {
    fn from(feature: &Feature) -> Self {
        Self {
            id: feature.id.to_string(),
            title: feature.title.clone(),
            slug: feature.slug.clone(),
            status: feature.status,
        }
    }
}

impl From<&Feature> for FeatureOverviewOutput {
    fn from(feature: &Feature) -> Self {
        Self {
            id: feature.id.to_string(),
            title: feature.title.clone(),
            slug: feature.slug.clone(),
            status: feature.status,
            folder: (&feature.folder).into(),
            scenarios: feature
                .scenarios
                .iter()
                .filter(|scenario| !scenario.background)
                .count(),
            fixtures: feature.fixtures.len(),
        }
    }
}

impl From<(&Feature, &FeatureWriting)> for PulledFeatureOutput {
    fn from((feature, writing): (&Feature, &FeatureWriting)) -> Self {
        Self {
            id: feature.id.to_string(),
            display_path: feature.display_path(),
            path: feature.file_path(),
            feature: feature.written_as(writing),
        }
    }
}

impl From<&Feature> for FeatureDetailedOutput {
    fn from(feature: &Feature) -> Self {
        Self {
            id: feature.id.to_string(),
            title: feature.title.clone(),
            slug: feature.slug.clone(),
            status: feature.status,
            description: feature.description.clone(),
            folder: (&feature.folder).into(),
            tags: feature.tags.iter().map(TagOutput::from).collect(),
            issues: feature
                .issues
                .iter()
                .map(FeatureIssueOutput::from)
                .collect(),
            scenarios: feature.scenarios.iter().map(ScenarioOutput::from).collect(),
            fixture_tables: feature
                .fixture_tables()
                .iter()
                .map(FeatureFixtureTableOutput::from)
                .collect(),
        }
    }
}

impl From<&FeatureIssue> for FeatureIssueOutput {
    fn from(issue: &FeatureIssue) -> Self {
        Self {
            id: issue.id.to_string(),
            issue_tracker: issue.issue_tracker,
            link: issue.link.clone(),
        }
    }
}

impl From<&Scenario> for ScenarioOutput {
    fn from(scenario: &Scenario) -> Self {
        Self {
            id: scenario.id.to_string(),
            kind: scenario.kind(),
            title: scenario.title.clone(),
            steps: scenario
                .steps
                .iter()
                .map(ScenarioStepOutput::from)
                .collect(),
            examples: scenario
                .examples()
                .into_iter()
                .map(|(name, values)| ExampleOutput { name, values })
                .collect(),
            tags: scenario.tags.iter().map(TagOutput::from).collect(),
        }
    }
}

impl From<&ScenarioStep> for ScenarioStepOutput {
    fn from(scenario_step: &ScenarioStep) -> Self {
        Self {
            id: scenario_step.id.to_string(),
            adverb: scenario_step.adverb,
            step: (&scenario_step.step).into(),
            params: scenario_step
                .parameters
                .iter()
                .map(StepParameterOutput::from)
                .collect(),
        }
    }
}

impl From<&StepParameter> for StepParameterOutput {
    fn from(parameter: &StepParameter) -> Self {
        match parameter {
            StepParameter::Inline {
                id,
                step_part_id,
                content,
                fixture_id,
            } => Self::Inline {
                id: id.to_string(),
                content: content.clone(),
                step_part: StepPartReferenceOutput {
                    id: step_part_id.to_string(),
                },
                fixture_id: fixture_id.map(|fixture_id| fixture_id.to_string()),
            },
            StepParameter::Multiline { id, content } => Self::Multiline {
                id: id.to_string(),
                content: content.clone(),
            },
            StepParameter::Table {
                id,
                content,
                header_row,
                header_column,
                fixture_cells,
            } => Self::Table {
                id: id.to_string(),
                content: content.clone(),
                header_row: *header_row,
                header_column: *header_column,
                fixture_cells: fixture_cells.clone(),
            },
        }
    }
}

impl From<&FeatureFixtureTable<'_>> for FeatureFixtureTableOutput {
    fn from(table: &FeatureFixtureTable<'_>) -> Self {
        let shown = table.fixtures.first();

        Self {
            entity: DomainEntitySummaryOutput {
                id: shown
                    .map(|fixture| fixture.entity_id.to_string())
                    .unwrap_or_default(),
                name: shown
                    .map(|fixture| fixture.entity_name.clone())
                    .unwrap_or_default(),
            },
            sentence: table.sentence(),
            columns: shown
                .iter()
                .flat_map(|fixture| &fixture.elements)
                .map(|element| FeatureFixtureColumnOutput {
                    id: element.member_id.to_string(),
                    name: element.name.clone(),
                })
                .collect(),
            fixtures: table
                .fixtures
                .iter()
                .map(|fixture| FeatureFixtureOutput {
                    id: fixture.id.to_string(),
                    name: fixture.name.clone(),
                    values: fixture
                        .elements
                        .iter()
                        .map(|element| element.value.clone())
                        .collect(),
                })
                .collect(),
        }
    }
}
