use super::FeatureEventPayload;
use crate::business::{
    entities::{
        feature::{
            Feature, FeatureEvent, FeatureEventBuilder, FeatureEventProcessor,
            FeatureProjectionContext, ScenarioStep, StepAdverb,
            feature_event_processor::FeatureProjection,
        },
        user::User,
    },
    error::{StepAdverbNotAllowedError, UnexpectedError},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangeStepAdverbPayload {
    scenario_step_id: Uuid,
    adverb: StepAdverb,
}

pub struct ChangeStepAdverbProcessor;

impl FeatureEventProcessor for ChangeStepAdverbProcessor {
    type Payload = ChangeStepAdverbPayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &ChangeStepAdverbPayload,
        _context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        if let Some(scenario_step) = feature.scenario_step_mut(payload.scenario_step_id) {
            scenario_step.adverb = payload.adverb;
        }

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn change_step_adverb(
        &self,
        scenario_step: &ScenarioStep,
        adverb: StepAdverb,
        author: &User,
    ) -> Result<FeatureEvent, StepAdverbNotAllowedError> {
        let allowed = [
            scenario_step.step.opening_adverb(),
            StepAdverb::And,
            StepAdverb::But,
        ];
        if !allowed.contains(&adverb) {
            return Err(StepAdverbNotAllowedError);
        }

        Ok(FeatureEventBuilder::between(self, author).recording(
            FeatureEventPayload::ChangeStepAdverb(ChangeStepAdverbPayload {
                scenario_step_id: scenario_step.id,
                adverb,
            }),
        ))
    }
}
