use super::FeatureEventPayload;
use crate::business::{
    entities::{
        feature::{
            Feature, FeatureEvent, FeatureEventBuilder, FeatureEventProcessor,
            FeatureProjectionContext, Scenario, feature_event_processor::FeatureProjection,
        },
        user::User,
    },
    error::{ScenarioNotABackgroundError, UnexpectedError},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

const DEFAULT_TITLE: &str = "Scenario title";

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TurnBackgroundIntoScenarioPayload {
    scenario_id: Uuid,
}

pub struct TurnBackgroundIntoScenarioProcessor;

impl FeatureEventProcessor for TurnBackgroundIntoScenarioProcessor {
    type Payload = TurnBackgroundIntoScenarioPayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &TurnBackgroundIntoScenarioPayload,
        _context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        let scenario = feature.scenario_mut(payload.scenario_id)?;
        scenario.background = false;
        scenario.title = DEFAULT_TITLE.to_owned();

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn turn_background_into_scenario(
        &self,
        scenario: &Scenario,
        author: &User,
    ) -> Result<FeatureEvent, ScenarioNotABackgroundError> {
        if !scenario.background {
            return Err(ScenarioNotABackgroundError);
        }

        Ok(FeatureEventBuilder::between(self, author).recording(
            FeatureEventPayload::TurnBackgroundIntoScenario(TurnBackgroundIntoScenarioPayload {
                scenario_id: scenario.id,
            }),
        ))
    }
}
