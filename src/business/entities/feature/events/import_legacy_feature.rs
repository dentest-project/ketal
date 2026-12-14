use crate::business::{
    entities::{
        feature::{
            Feature, FeatureEventProcessor, FeatureIssue, FeatureProjectionContext, FeatureStatus,
            Scenario, ScenarioStep, StepAdverb, StepParameter,
            feature_event_processor::FeatureProjection,
        },
        organization_issue_tracker::IssueTracker,
    },
    error::UnexpectedError,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportLegacyFeaturePayload {
    folder_id: Uuid,
    title: String,
    slug: String,
    description: String,
    status: FeatureStatus,
    tag_ids: Vec<Uuid>,
    issues: Vec<LegacyIssue>,
    scenarios: Vec<LegacyScenario>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LegacyIssue {
    issue_id: Uuid,
    issue_tracker: IssueTracker,
    link: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LegacyScenario {
    scenario_id: Uuid,
    background: bool,
    title: String,
    examples: Vec<(String, Vec<String>)>,
    tag_ids: Vec<Uuid>,
    steps: Vec<LegacyScenarioStep>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LegacyScenarioStep {
    scenario_step_id: Uuid,
    step_id: Uuid,
    adverb: StepAdverb,
    parameters: Vec<StepParameter>,
}

pub struct ImportLegacyFeatureProcessor;

impl FeatureEventProcessor for ImportLegacyFeatureProcessor {
    type Payload = ImportLegacyFeaturePayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &ImportLegacyFeaturePayload,
        context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let FeatureProjection::NotCreated(id) = projection else {
            return Err(UnexpectedError);
        };

        Ok(Feature {
            id,
            folder: context.folder(payload.folder_id)?,
            title: payload.title.clone(),
            slug: payload.slug.clone(),
            description: payload.description.clone(),
            status: payload.status,
            tags: payload
                .tag_ids
                .iter()
                .filter_map(|tag_id| context.tag(*tag_id))
                .collect(),
            issues: payload
                .issues
                .iter()
                .map(|issue| FeatureIssue {
                    id: issue.issue_id,
                    issue_tracker: issue.issue_tracker,
                    link: issue.link.clone(),
                })
                .collect(),
            scenarios: payload
                .scenarios
                .iter()
                .map(|scenario| Scenario {
                    id: scenario.scenario_id,
                    background: scenario.background,
                    title: scenario.title.clone(),
                    steps: scenario
                        .steps
                        .iter()
                        .filter_map(|scenario_step| {
                            Some(ScenarioStep {
                                id: scenario_step.scenario_step_id,
                                adverb: scenario_step.adverb,
                                step: context.step(scenario_step.step_id)?,
                                parameters: scenario_step.parameters.clone(),
                            })
                        })
                        .collect(),
                    examples: scenario.examples.clone(),
                    tags: scenario
                        .tag_ids
                        .iter()
                        .filter_map(|tag_id| context.tag(*tag_id))
                        .collect(),
                })
                .collect(),
            fixtures: Vec::new(),
        })
    }
}
