use super::AssistantAuthorizationCode;
use std::time::{Duration, SystemTime};

impl AssistantAuthorizationCode {
    pub(crate) fn issued_minutes_ago(&mut self, minutes: u64) {
        self.issued_at = SystemTime::now()
            .checked_sub(Duration::from_secs(minutes * 60))
            .unwrap_or(self.issued_at);
    }
}
