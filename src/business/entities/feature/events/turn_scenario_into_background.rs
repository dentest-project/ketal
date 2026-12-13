use super::FeatureEventPayload;
use crate::business::{
    entities::{
        feature::{
            Feature, FeatureEvent, FeatureEventBuilder, FeatureEventProcessor,
            FeatureProjectionContext, Scenario, feature_event_processor::FeatureProjection,
        },
        user::User,
    },
    error::{ScenarioCannotBecomeBackgroundError, UnexpectedError},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TurnScenarioIntoBackgroundPayload {
    scenario_id: Uuid,
}

pub struct TurnScenarioIntoBackgroundProcessor;

impl FeatureEventProcessor for TurnScenarioIntoBackgroundProcessor {
    type Payload = TurnScenarioIntoBackgroundPayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &TurnScenarioIntoBackgroundPayload,
        _context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        let scenario = feature.scenario_mut(payload.scenario_id)?;
        scenario.background = true;
        scenario.title = String::new();

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn turn_scenario_into_background(
        &self,
        scenario: &Scenario,
        author: &User,
    ) -> Result<FeatureEvent, ScenarioCannotBecomeBackgroundError> {
        let is_first = self.position_of(scenario) == Some(0);
        if !is_first || scenario.background || !scenario.placeholders().is_empty() {
            return Err(ScenarioCannotBecomeBackgroundError);
        }

        Ok(FeatureEventBuilder::between(self, author).recording(
            FeatureEventPayload::TurnScenarioIntoBackground(TurnScenarioIntoBackgroundPayload {
                scenario_id: scenario.id,
            }),
        ))
    }
}
