use super::FeatureEventPayload;
use crate::business::{
    entities::{
        feature::{
            Feature, FeatureEvent, FeatureEventBuilder, FeatureEventProcessor,
            FeatureProjectionContext, Scenario, ScenarioStep, StepAdverb, StepParameter,
            feature_event_processor::FeatureProjection,
        },
        user::User,
    },
    error::UnexpectedError,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CopiedScenarioStep {
    scenario_step_id: Uuid,
    step_id: Uuid,
    adverb: StepAdverb,
    parameters: Vec<StepParameter>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CopyBackgroundFromFeaturePayload {
    background_id: Uuid,
    steps: Vec<CopiedScenarioStep>,
    examples: Vec<(String, Vec<String>)>,
    tag_ids: Vec<Uuid>,
}

pub struct CopyBackgroundFromFeatureProcessor;

impl FeatureEventProcessor for CopyBackgroundFromFeatureProcessor {
    type Payload = CopyBackgroundFromFeaturePayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &CopyBackgroundFromFeaturePayload,
        context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        let background = feature.scenario_mut(payload.background_id)?;
        background.steps = payload
            .steps
            .iter()
            .filter_map(|copied| {
                Some(ScenarioStep {
                    id: copied.scenario_step_id,
                    adverb: copied.adverb,
                    step: context.step(copied.step_id)?,
                    parameters: copied.parameters.clone(),
                })
            })
            .collect();
        background.examples = payload.examples.clone();
        background.tags = payload
            .tag_ids
            .iter()
            .filter_map(|tag_id| context.tag(*tag_id))
            .collect();

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn copy_background(
        &self,
        background: &Scenario,
        source_background: &Scenario,
        author: &User,
    ) -> FeatureEvent {
        FeatureEventBuilder::between(self, author).recording(
            FeatureEventPayload::CopyBackgroundFromFeature(CopyBackgroundFromFeaturePayload {
                background_id: background.id,
                steps: source_background
                    .steps
                    .iter()
                    .map(|scenario_step| CopiedScenarioStep {
                        scenario_step_id: Uuid::new_v4(),
                        step_id: scenario_step.step.id,
                        adverb: scenario_step.adverb,
                        parameters: scenario_step
                            .parameters
                            .iter()
                            .map(StepParameter::copied)
                            .collect(),
                    })
                    .collect(),
                examples: source_background.examples.clone(),
                tag_ids: source_background.tags.iter().map(|tag| tag.id).collect(),
            }),
        )
    }
}
