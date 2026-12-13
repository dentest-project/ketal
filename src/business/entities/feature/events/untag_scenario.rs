use super::FeatureEventPayload;
use crate::business::{
    entities::{
        feature::{
            Feature, FeatureEvent, FeatureEventBuilder, FeatureEventProcessor,
            FeatureProjectionContext, Scenario, feature_event_processor::FeatureProjection,
        },
        user::User,
    },
    error::{ScenarioNotTaggedError, UnexpectedError},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UntagScenarioPayload {
    scenario_id: Uuid,
    tag_id: Uuid,
}

pub struct UntagScenarioProcessor;

impl FeatureEventProcessor for UntagScenarioProcessor {
    type Payload = UntagScenarioPayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &UntagScenarioPayload,
        _context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        feature
            .scenario_mut(payload.scenario_id)?
            .tags
            .retain(|tag| tag.id != payload.tag_id);

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn untag_scenario(
        &self,
        scenario: &Scenario,
        tag_id: Uuid,
        author: &User,
    ) -> Result<FeatureEvent, ScenarioNotTaggedError> {
        if !scenario.tags.iter().any(|tag| tag.id == tag_id) {
            return Err(ScenarioNotTaggedError);
        }

        Ok(FeatureEventBuilder::between(self, author).recording(
            FeatureEventPayload::UntagScenario(UntagScenarioPayload {
                scenario_id: scenario.id,
                tag_id,
            }),
        ))
    }
}
