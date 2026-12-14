use super::AccessToken;
use std::time::{Duration, SystemTime};
use uuid::Uuid;

impl AccessToken {
    pub(crate) fn id(&self) -> Uuid {
        self.id
    }

    pub(crate) fn expired_minutes_ago(&mut self, minutes: u64) {
        self.expires_at = SystemTime::now().checked_sub(Duration::from_secs(minutes * 60));
    }
}
