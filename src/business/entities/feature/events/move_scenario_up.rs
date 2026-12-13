use super::FeatureEventPayload;
use crate::business::{
    entities::{
        feature::{
            Feature, FeatureEvent, FeatureEventBuilder, FeatureEventProcessor,
            FeatureProjectionContext, Scenario, feature_event_processor::FeatureProjection,
        },
        user::User,
    },
    error::{ScenarioCannotMoveUpError, UnexpectedError},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveScenarioUpPayload {
    scenario_id: Uuid,
}

pub struct MoveScenarioUpProcessor;

impl FeatureEventProcessor for MoveScenarioUpProcessor {
    type Payload = MoveScenarioUpPayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &MoveScenarioUpPayload,
        _context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        let position = feature
            .scenarios
            .iter()
            .position(|scenario| scenario.id == payload.scenario_id)
            .filter(|position| *position > 0)
            .ok_or(UnexpectedError)?;
        feature.scenarios.swap(position - 1, position);

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn move_scenario_up(
        &self,
        scenario: &Scenario,
        author: &User,
    ) -> Result<FeatureEvent, ScenarioCannotMoveUpError> {
        let position = self
            .position_of(scenario)
            .ok_or(ScenarioCannotMoveUpError)?;
        let follows_the_background =
            position == 1 && self.scenarios.first().is_some_and(|first| first.background);
        if position == 0 || follows_the_background {
            return Err(ScenarioCannotMoveUpError);
        }

        Ok(FeatureEventBuilder::between(self, author).recording(
            FeatureEventPayload::MoveScenarioUp(MoveScenarioUpPayload {
                scenario_id: scenario.id,
            }),
        ))
    }
}
