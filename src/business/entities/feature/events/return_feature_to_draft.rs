use super::FeatureEventPayload;
use crate::business::{
    entities::{
        feature::{
            Feature, FeatureEvent, FeatureEventBuilder, FeatureEventProcessor,
            FeatureProjectionContext, FeatureStatus, feature_event_processor::FeatureProjection,
        },
        user::User,
    },
    error::{FeatureNotLiveError, UnexpectedError},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct ReturnFeatureToDraftPayload {}

pub struct ReturnFeatureToDraftProcessor;

impl FeatureEventProcessor for ReturnFeatureToDraftProcessor {
    type Payload = ReturnFeatureToDraftPayload;

    fn process(
        &self,
        projection: FeatureProjection,
        _payload: &ReturnFeatureToDraftPayload,
        _context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        feature.status = FeatureStatus::Draft;

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn return_to_draft(
        &self,
        author: &User,
    ) -> Result<FeatureEvent, FeatureNotLiveError> {
        if self.status != FeatureStatus::Live {
            return Err(FeatureNotLiveError);
        }

        Ok(FeatureEventBuilder::between(self, author).recording(
            FeatureEventPayload::ReturnFeatureToDraft(ReturnFeatureToDraftPayload {}),
        ))
    }
}
