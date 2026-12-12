pub mod user_builder;
pub mod user_gateway;
pub mod user_presenter;

#[cfg(test)]
mod user_test_stub;

pub use user_builder::UserBuilder;

use crate::business::{
    error::ResetPasswordRequestTooEarlyError,
    services::{PasswordDecoder, PasswordDecoderResult},
};
use std::time::{Duration, SystemTime};
use uuid::Uuid;

const RESET_PASSWORD_REQUEST_COOLDOWN: Duration = Duration::from_secs(2 * 60 * 60);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct User {
    pub(super) id: Uuid,
    username: String,
    email: String,
    password: String,
    roles: Vec<String>,
    last_reset_password_request: Option<SystemTime>,
    reset_password_code: Option<String>,
}

impl User {
    pub(crate) fn has_password(
        &self,
        password: &str,
        password_decoder: &dyn PasswordDecoder,
    ) -> PasswordDecoderResult<bool> {
        password_decoder.matches(password, &self.password)
    }

    pub(crate) fn ensure_can_request_password_reset(
        &self,
    ) -> Result<(), ResetPasswordRequestTooEarlyError> {
        match self.reset_password_request_remaining_cooldown_minutes() {
            Some(remaining_minutes) => {
                Err(ResetPasswordRequestTooEarlyError::new(remaining_minutes))
            }
            None => Ok(()),
        }
    }

    pub(crate) fn define_reset_password_code(&mut self, code: String) {
        self.reset_password_code = Some(code);
        self.last_reset_password_request = Some(SystemTime::now());
    }

    pub(crate) fn reset_password(&mut self, password: String) {
        self.password = password;
        self.reset_password_code = None;
    }

    pub(crate) fn update_personal_information(
        &mut self,
        username: String,
        email: String,
        password: Option<String>,
    ) {
        self.username = username;
        self.email = email;

        if let Some(password) = password {
            self.password = password;
        }
    }

    fn reset_password_request_remaining_cooldown_minutes(&self) -> Option<u64> {
        let last_reset_password_request = self.last_reset_password_request?;
        let elapsed = SystemTime::now()
            .duration_since(last_reset_password_request)
            .unwrap_or(Duration::ZERO);

        if elapsed >= RESET_PASSWORD_REQUEST_COOLDOWN {
            return None;
        }

        let remaining_cooldown = RESET_PASSWORD_REQUEST_COOLDOWN - elapsed;
        let seconds =
            remaining_cooldown.as_secs() + u64::from(remaining_cooldown.subsec_nanos() > 0);

        Some(seconds.div_ceil(60).max(1))
    }
}
