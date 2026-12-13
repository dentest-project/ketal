use super::FeatureEventPayload;
use crate::business::{
    entities::{
        feature::{
            Feature, FeatureEvent, FeatureEventBuilder, FeatureEventProcessor,
            FeatureProjectionContext, feature_event_processor::FeatureProjection,
        },
        tag::Tag,
        user::User,
    },
    error::{FeatureAlreadyTaggedError, UnexpectedError},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TagFeaturePayload {
    tag_id: Uuid,
}

pub struct TagFeatureProcessor;

impl FeatureEventProcessor for TagFeatureProcessor {
    type Payload = TagFeaturePayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &TagFeaturePayload,
        context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        if let Some(tag) = context.tag(payload.tag_id) {
            feature.tags.push(tag);
        }

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn tag(
        &self,
        tag: &Tag,
        author: &User,
    ) -> Result<FeatureEvent, FeatureAlreadyTaggedError> {
        if self.tags.iter().any(|existing| existing.id == tag.id) {
            return Err(FeatureAlreadyTaggedError);
        }

        Ok(
            FeatureEventBuilder::between(self, author).recording(FeatureEventPayload::TagFeature(
                TagFeaturePayload { tag_id: tag.id },
            )),
        )
    }
}
