use super::events::FeatureEventPayload;
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeatureEvent {
    pub(super) id: Uuid,
    pub(super) feature_id: Uuid,
    pub(super) author_id: Option<Uuid>,
    pub(super) payload: FeatureEventPayload,
}
