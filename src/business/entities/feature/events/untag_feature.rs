use super::FeatureEventPayload;
use crate::business::{
    entities::{
        feature::{
            Feature, FeatureEvent, FeatureEventBuilder, FeatureEventProcessor,
            FeatureProjectionContext, feature_event_processor::FeatureProjection,
        },
        user::User,
    },
    error::{FeatureNotTaggedError, UnexpectedError},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UntagFeaturePayload {
    tag_id: Uuid,
}

pub struct UntagFeatureProcessor;

impl FeatureEventProcessor for UntagFeatureProcessor {
    type Payload = UntagFeaturePayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &UntagFeaturePayload,
        _context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        feature.tags.retain(|tag| tag.id != payload.tag_id);

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn untag(
        &self,
        tag_id: Uuid,
        author: &User,
    ) -> Result<FeatureEvent, FeatureNotTaggedError> {
        if !self.tags.iter().any(|tag| tag.id == tag_id) {
            return Err(FeatureNotTaggedError);
        }

        Ok(
            FeatureEventBuilder::between(self, author).recording(
                FeatureEventPayload::UntagFeature(UntagFeaturePayload { tag_id }),
            ),
        )
    }
}
