use super::AssistantConnection;
use std::time::{Duration, SystemTime};
use uuid::Uuid;

impl AssistantConnection {
    pub(crate) fn id(&self) -> Uuid {
        self.id
    }

    pub(crate) fn refreshable_until_minutes_ago(&mut self, minutes: u64) {
        self.refreshable_until = SystemTime::now()
            .checked_sub(Duration::from_secs(minutes * 60))
            .unwrap_or(self.refreshable_until);
    }
}
