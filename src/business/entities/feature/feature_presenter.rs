use super::{Feature, FeatureIssue, FeatureWriting, Scenario, ScenarioStep, StepParameter};
use crate::business::usecases::outputs::{
    feature::{
        ExampleOutput, FeatureDetailedOutput, FeatureIssueOutput, FeatureSummaryOutput,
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
            } => Self::Inline {
                id: id.to_string(),
                content: content.clone(),
                step_part: StepPartReferenceOutput {
                    id: step_part_id.to_string(),
                },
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
            } => Self::Table {
                id: id.to_string(),
                content: content.clone(),
                header_row: *header_row,
                header_column: *header_column,
            },
        }
    }
}
