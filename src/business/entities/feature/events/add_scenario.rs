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
pub struct AddScenarioPayload {
    scenario_id: Uuid,
    title: String,
}

pub struct AddScenarioProcessor;

impl FeatureEventProcessor for AddScenarioProcessor {
    type Payload = AddScenarioPayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &AddScenarioPayload,
        _context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        feature.scenarios.push(Scenario {
            id: payload.scenario_id,
            background: false,
            title: payload.title.clone(),
            steps: Vec::new(),
            examples: Vec::new(),
            tags: Vec::new(),
        });

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn add_scenario(&self, title: String, author: &User) -> FeatureEvent {
        FeatureEventBuilder::between(self, author).recording(FeatureEventPayload::AddScenario(
            AddScenarioPayload {
                scenario_id: Uuid::new_v4(),
                title,
            },
        ))
    }
}
