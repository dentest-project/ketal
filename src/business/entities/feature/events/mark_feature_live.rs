use super::FeatureEventPayload;
use crate::business::{
    entities::{
        feature::{
            Feature, FeatureEvent, FeatureEventBuilder, FeatureEventProcessor,
            FeatureProjectionContext, FeatureStatus, feature_event_processor::FeatureProjection,
        },
        user::User,
    },
    error::{FeatureNotReadyToDevError, UnexpectedError},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct MarkFeatureLivePayload {}

pub struct MarkFeatureLiveProcessor;

impl FeatureEventProcessor for MarkFeatureLiveProcessor {
    type Payload = MarkFeatureLivePayload;

    fn process(
        &self,
        projection: FeatureProjection,
        _payload: &MarkFeatureLivePayload,
        _context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        feature.status = FeatureStatus::Live;

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn mark_live(
        &self,
        author: &User,
    ) -> Result<FeatureEvent, FeatureNotReadyToDevError> {
        if self.status != FeatureStatus::ReadyToDev {
            return Err(FeatureNotReadyToDevError);
        }

        Ok(FeatureEventBuilder::between(self, author).recording(
            FeatureEventPayload::MarkFeatureLive(MarkFeatureLivePayload {}),
        ))
    }
}
