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
pub struct RenameFeaturePayload {
    title: String,
}

pub struct RenameFeatureProcessor;

impl FeatureEventProcessor for RenameFeatureProcessor {
    type Payload = RenameFeaturePayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &RenameFeaturePayload,
        _context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        feature.slug = Feature::slug_of(&payload.title);
        feature.title = payload.title.clone();

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn rename(&self, title: String, author: &User) -> FeatureEvent {
        FeatureEventBuilder::between(self, author).recording(FeatureEventPayload::RenameFeature(
            RenameFeaturePayload { title },
        ))
    }
}
