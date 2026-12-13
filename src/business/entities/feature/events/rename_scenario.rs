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
pub struct RenameScenarioPayload {
    scenario_id: Uuid,
    title: String,
}

pub struct RenameScenarioProcessor;

impl FeatureEventProcessor for RenameScenarioProcessor {
    type Payload = RenameScenarioPayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &RenameScenarioPayload,
        _context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        feature.scenario_mut(payload.scenario_id)?.title = payload.title.clone();

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn rename_scenario(
        &self,
        scenario: &Scenario,
        title: String,
        author: &User,
    ) -> FeatureEvent {
        FeatureEventBuilder::between(self, author).recording(FeatureEventPayload::RenameScenario(
            RenameScenarioPayload {
                scenario_id: scenario.id,
                title,
            },
        ))
    }
}
