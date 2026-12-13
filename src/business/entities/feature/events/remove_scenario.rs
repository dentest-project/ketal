use super::FeatureEventPayload;
use crate::business::{
    entities::{
        feature::{
            Feature, FeatureEvent, FeatureEventBuilder, FeatureEventProcessor,
            FeatureProjectionContext, Scenario, feature_event_processor::FeatureProjection,
        },
        user::User,
    },
    error::UnexpectedError,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoveScenarioPayload {
    scenario_id: Uuid,
}

pub struct RemoveScenarioProcessor;

impl FeatureEventProcessor for RemoveScenarioProcessor {
    type Payload = RemoveScenarioPayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &RemoveScenarioPayload,
        _context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        feature
            .scenarios
            .retain(|scenario| scenario.id != payload.scenario_id);

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn remove_scenario(&self, scenario: &Scenario, author: &User) -> FeatureEvent {
        FeatureEventBuilder::between(self, author).recording(FeatureEventPayload::RemoveScenario(
            RemoveScenarioPayload {
                scenario_id: scenario.id,
            },
        ))
    }
}
