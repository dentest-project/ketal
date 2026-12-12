use super::User;
use std::time::{Duration, SystemTime};
use uuid::Uuid;

impl User {
    pub(crate) fn id(&self) -> Uuid {
        self.id
    }

    pub(crate) fn username(&self) -> &str {
        &self.username
    }

    pub(crate) fn requested_password_reset_minutes_ago(&mut self, code: String, minutes: u64) {
        self.reset_password_code = Some(code);
        self.last_reset_password_request =
            SystemTime::now().checked_sub(Duration::from_secs(minutes * 60));
    }
}
