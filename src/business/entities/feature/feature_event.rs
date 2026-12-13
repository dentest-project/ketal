use super::events::FeatureEventPayload;
use crate::business::error::UnexpectedError;
use chrono::{DateTime, Utc};
use serde_json::{Map, Value};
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
        match self.recorded()?.remove("event") {
            Some(Value::String(name)) => Ok(name),
            _ => Err(UnexpectedError),
        }
    }

    pub(crate) fn details(&self) -> Result<Value, UnexpectedError> {
        self.recorded()?.remove("payload").ok_or(UnexpectedError)
    }

    pub(crate) fn author_id(&self) -> Option<Uuid> {
        self.author_id
    }

    pub(crate) fn happened_at(&self) -> Result<DateTime<Utc>, UnexpectedError> {
        let (seconds, nanoseconds) = self.id.get_timestamp().ok_or(UnexpectedError)?.to_unix();
        let seconds = i64::try_from(seconds).map_err(|_| UnexpectedError)?;

        DateTime::from_timestamp(seconds, nanoseconds).ok_or(UnexpectedError)
    }

    fn recorded(&self) -> Result<Map<String, Value>, UnexpectedError> {
        match serde_json::to_value(&self.payload).map_err(|_| UnexpectedError)? {
            Value::Object(recorded) => Ok(recorded),
            _ => Err(UnexpectedError),
        }
    }
}
