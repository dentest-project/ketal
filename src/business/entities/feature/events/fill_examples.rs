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
pub struct FillExamplesPayload {
    scenario_id: Uuid,
    examples: Vec<(String, Vec<String>)>,
}

pub struct FillExamplesProcessor;

impl FeatureEventProcessor for FillExamplesProcessor {
    type Payload = FillExamplesPayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &FillExamplesPayload,
        _context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        feature.scenario_mut(payload.scenario_id)?.examples = payload.examples.clone();

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn fill_examples(
        &self,
        scenario: &Scenario,
        examples: Vec<(String, Vec<String>)>,
        author: &User,
    ) -> FeatureEvent {
        FeatureEventBuilder::between(self, author).recording(FeatureEventPayload::FillExamples(
            FillExamplesPayload {
                scenario_id: scenario.id,
                examples,
            },
        ))
    }
}
