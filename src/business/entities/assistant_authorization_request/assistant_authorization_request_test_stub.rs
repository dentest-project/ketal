use super::AssistantAuthorizationRequest;
use std::time::{Duration, SystemTime};
use uuid::Uuid;

impl AssistantAuthorizationRequest {
    pub(crate) fn id(&self) -> Uuid {
        self.id
    }

    pub(crate) fn requested_minutes_ago(&mut self, minutes: u64) {
        self.requested_at = SystemTime::now()
            .checked_sub(Duration::from_secs(minutes * 60))
            .unwrap_or(self.requested_at);
    }
}
