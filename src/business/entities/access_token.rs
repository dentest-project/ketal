pub mod access_token_builder;
pub mod access_token_gateway;
pub mod access_token_presenter;

#[cfg(test)]
mod access_token_test_stub;

pub use access_token_builder::AccessTokenBuilder;

use super::{assistant_scope::AssistantScope, user::User};
use crate::business::error::AccessTokenNotFoundError;
use serde::Deserialize;
use std::time::{Duration, SystemTime};
use uuid::Uuid;

const SECRET_PREFIX: &str = "dentest_pat_";
const DAY: Duration = Duration::from_secs(24 * 60 * 60);
const TIME_BETWEEN_REMEMBERED_USES: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub enum AccessTokenLifetime {
    #[serde(rename = "30_days")]
    ThirtyDays,
    #[default]
    #[serde(rename = "90_days")]
    NinetyDays,
    #[serde(rename = "1_year")]
    OneYear,
    #[serde(rename = "no_expiry")]
    NoExpiry,
}

impl AccessTokenLifetime {
    fn ending_after(self, start: SystemTime) -> Option<SystemTime> {
        let days = match self {
            Self::ThirtyDays => 30,
            Self::NinetyDays => 90,
            Self::OneYear => 365,
            Self::NoExpiry => return None,
        };

        Some(start + DAY * days)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccessToken {
    id: Uuid,
    user: User,
    name: String,
    scopes: Vec<AssistantScope>,
    secret_hash: String,
    created_at: SystemTime,
    expires_at: Option<SystemTime>,
    last_used_at: Option<SystemTime>,
}

impl AccessToken {
    pub(crate) fn secret_ending_with(random_part: &str) -> String {
        format!("{SECRET_PREFIX}{random_part}")
    }

    pub(crate) fn can_be(secret: &str) -> bool {
        secret.starts_with(SECRET_PREFIX)
    }

    pub(crate) fn ensure_belongs_to(&self, user: &User) -> Result<(), AccessTokenNotFoundError> {
        if self.belongs_to(user) {
            Ok(())
        } else {
            Err(AccessTokenNotFoundError)
        }
    }

    pub(crate) fn belongs_to(&self, user: &User) -> bool {
        self.user.id == user.id
    }

    pub(crate) fn is_expired(&self) -> bool {
        self.expires_at
            .is_some_and(|expires_at| SystemTime::now() > expires_at)
    }

    pub(crate) fn remember_use(&mut self) -> bool {
        let now = SystemTime::now();
        let is_worth_remembering = self.last_used_at.is_none_or(|last_used_at| {
            now.duration_since(last_used_at)
                .is_ok_and(|elapsed| elapsed >= TIME_BETWEEN_REMEMBERED_USES)
        });
        if is_worth_remembering {
            self.last_used_at = Some(now);
        }

        is_worth_remembering
    }
}
