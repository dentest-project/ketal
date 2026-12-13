use super::FeatureEventPayload;
use crate::business::{
    entities::{
        feature::{
            Feature, FeatureEvent, FeatureEventBuilder, FeatureEventProcessor,
            FeatureProjectionContext, Scenario, feature_event_processor::FeatureProjection,
        },
        tag::Tag,
        user::User,
    },
    error::{ScenarioAlreadyTaggedError, UnexpectedError},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TagScenarioPayload {
    scenario_id: Uuid,
    tag_id: Uuid,
}

pub struct TagScenarioProcessor;

impl FeatureEventProcessor for TagScenarioProcessor {
    type Payload = TagScenarioPayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &TagScenarioPayload,
        context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        let scenario = feature.scenario_mut(payload.scenario_id)?;
        if let Some(tag) = context.tag(payload.tag_id) {
            scenario.tags.push(tag);
        }

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn tag_scenario(
        &self,
        scenario: &Scenario,
        tag: &Tag,
        author: &User,
    ) -> Result<FeatureEvent, ScenarioAlreadyTaggedError> {
        if scenario.tags.iter().any(|existing| existing.id == tag.id) {
            return Err(ScenarioAlreadyTaggedError);
        }

        Ok(
            FeatureEventBuilder::between(self, author).recording(FeatureEventPayload::TagScenario(
                TagScenarioPayload {
                    scenario_id: scenario.id,
                    tag_id: tag.id,
                },
            )),
        )
    }
}
