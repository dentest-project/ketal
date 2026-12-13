use super::FeatureEventPayload;
use crate::business::{
    entities::{
        feature::{
            Feature, FeatureEvent, FeatureEventBuilder, FeatureEventProcessor,
            FeatureProjectionContext, Scenario, feature_event_processor::FeatureProjection,
        },
        user::User,
    },
    error::{ScenarioCannotMoveDownError, UnexpectedError},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveScenarioDownPayload {
    scenario_id: Uuid,
}

pub struct MoveScenarioDownProcessor;

impl FeatureEventProcessor for MoveScenarioDownProcessor {
    type Payload = MoveScenarioDownPayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &MoveScenarioDownPayload,
        _context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        let last = feature.scenarios.len().saturating_sub(1);
        let position = feature
            .scenarios
            .iter()
            .position(|scenario| scenario.id == payload.scenario_id)
            .filter(|position| *position < last)
            .ok_or(UnexpectedError)?;
        feature.scenarios.swap(position, position + 1);

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn move_scenario_down(
        &self,
        scenario: &Scenario,
        author: &User,
    ) -> Result<FeatureEvent, ScenarioCannotMoveDownError> {
        let position = self
            .position_of(scenario)
            .ok_or(ScenarioCannotMoveDownError)?;
        if position + 1 >= self.scenarios.len() || scenario.background {
            return Err(ScenarioCannotMoveDownError);
        }

        Ok(FeatureEventBuilder::between(self, author).recording(
            FeatureEventPayload::MoveScenarioDown(MoveScenarioDownPayload {
                scenario_id: scenario.id,
            }),
        ))
    }
}
