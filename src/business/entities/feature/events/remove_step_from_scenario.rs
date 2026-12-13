use super::FeatureEventPayload;
use crate::business::{
    entities::{
        feature::{
            Feature, FeatureEvent, FeatureEventBuilder, FeatureEventProcessor,
            FeatureProjectionContext, ScenarioStep, feature_event_processor::FeatureProjection,
        },
        user::User,
    },
    error::UnexpectedError,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoveStepFromScenarioPayload {
    scenario_step_id: Uuid,
}

pub struct RemoveStepFromScenarioProcessor;

impl FeatureEventProcessor for RemoveStepFromScenarioProcessor {
    type Payload = RemoveStepFromScenarioPayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &RemoveStepFromScenarioPayload,
        _context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        for scenario in &mut feature.scenarios {
            scenario
                .steps
                .retain(|scenario_step| scenario_step.id != payload.scenario_step_id);
        }

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn remove_step_from_scenario(
        &self,
        scenario_step: &ScenarioStep,
        author: &User,
    ) -> FeatureEvent {
        FeatureEventBuilder::between(self, author).recording(
            FeatureEventPayload::RemoveStepFromScenario(RemoveStepFromScenarioPayload {
                scenario_step_id: scenario_step.id,
            }),
        )
    }
}
