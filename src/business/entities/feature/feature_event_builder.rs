use super::{Feature, FeatureEvent, events::FeatureEventPayload};
use crate::business::entities::user::User;
use uuid::Uuid;

pub struct FeatureEventBuilder {
    feature_id: Uuid,
    author_id: Uuid,
}

impl FeatureEventBuilder {
    pub(super) fn between(feature: &Feature, author: &User) -> Self {
        Self {
            feature_id: feature.id,
            author_id: author.id,
        }
    }

    pub(super) fn recording(self, payload: FeatureEventPayload) -> FeatureEvent {
        FeatureEvent {
            id: Uuid::now_v7(),
            feature_id: self.feature_id,
            author_id: Some(self.author_id),
            payload,
        }
    }
}
