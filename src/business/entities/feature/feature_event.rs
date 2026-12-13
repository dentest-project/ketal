use super::events::FeatureEventPayload;
use crate::business::error::UnexpectedError;
use serde_json::Value;
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeatureEvent {
    pub(super) id: Uuid,
    pub(super) feature_id: Uuid,
    pub(super) author_id: Option<Uuid>,
    pub(super) payload: FeatureEventPayload,
}

impl FeatureEvent {
    pub(crate) fn name(&self) -> Result<String, UnexpectedError> {
        match serde_json::to_value(&self.payload).map_err(|_| UnexpectedError)? {
            Value::Object(mut recorded) => match recorded.remove("event") {
                Some(Value::String(name)) => Ok(name),
                _ => Err(UnexpectedError),
            },
            _ => Err(UnexpectedError),
        }
    }
}
