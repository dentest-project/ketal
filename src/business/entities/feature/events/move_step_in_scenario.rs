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
pub struct MoveStepInScenarioPayload {
    scenario_step_id: Uuid,
    position: usize,
}

pub struct MoveStepInScenarioProcessor;

impl FeatureEventProcessor for MoveStepInScenarioProcessor {
    type Payload = MoveStepInScenarioPayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &MoveStepInScenarioPayload,
        _context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        for scenario in &mut feature.scenarios {
            if let Some(current) = scenario
                .steps
                .iter()
                .position(|scenario_step| scenario_step.id == payload.scenario_step_id)
            {
                let scenario_step = scenario.steps.remove(current);
                let position = payload.position.min(scenario.steps.len());
                scenario.steps.insert(position, scenario_step);
            }
        }

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn move_step_in_scenario(
        &self,
        scenario_step: &ScenarioStep,
        position: usize,
        author: &User,
    ) -> FeatureEvent {
        FeatureEventBuilder::between(self, author).recording(
            FeatureEventPayload::MoveStepInScenario(MoveStepInScenarioPayload {
                scenario_step_id: scenario_step.id,
                position,
            }),
        )
    }
}
