use super::FeatureEventPayload;
use crate::business::{
    entities::{
        feature::{
            Feature, FeatureEvent, FeatureEventBuilder, FeatureEventProcessor,
            FeatureProjectionContext, FeatureStatus, feature_event_processor::FeatureProjection,
        },
        user::User,
    },
    error::{FeatureNotDraftError, UnexpectedError},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct MarkFeatureReadyToDevPayload {}

pub struct MarkFeatureReadyToDevProcessor;

impl FeatureEventProcessor for MarkFeatureReadyToDevProcessor {
    type Payload = MarkFeatureReadyToDevPayload;

    fn process(
        &self,
        projection: FeatureProjection,
        _payload: &MarkFeatureReadyToDevPayload,
        _context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        feature.status = FeatureStatus::ReadyToDev;

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn mark_ready_to_dev(
        &self,
        author: &User,
    ) -> Result<FeatureEvent, FeatureNotDraftError> {
        if self.status != FeatureStatus::Draft {
            return Err(FeatureNotDraftError);
        }

        Ok(FeatureEventBuilder::between(self, author).recording(
            FeatureEventPayload::MarkFeatureReadyToDev(MarkFeatureReadyToDevPayload {}),
        ))
    }
}
