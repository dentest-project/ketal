use super::FeatureEventPayload;
use crate::business::{
    entities::{
        feature::{
            Feature, FeatureEvent, FeatureEventBuilder, FeatureEventProcessor,
            FeatureProjectionContext, feature_event_processor::FeatureProjection,
        },
        user::User,
    },
    error::UnexpectedError,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DescribeFeaturePayload {
    description: String,
}

pub struct DescribeFeatureProcessor;

impl FeatureEventProcessor for DescribeFeatureProcessor {
    type Payload = DescribeFeaturePayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &DescribeFeaturePayload,
        _context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        feature.description = payload.description.clone();

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn describe(&self, description: String, author: &User) -> FeatureEvent {
        FeatureEventBuilder::between(self, author).recording(FeatureEventPayload::DescribeFeature(
            DescribeFeaturePayload { description },
        ))
    }
}
