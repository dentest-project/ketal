pub mod assistant_connection_builder;
pub mod assistant_connection_gateway;
pub mod assistant_connection_presenter;

#[cfg(test)]
mod assistant_connection_test_stub;

pub use assistant_connection_builder::AssistantConnectionBuilder;

use super::{assistant_scope::AssistantScope, user::User};
use crate::business::{
    error::{
        AssistantConnectionNotFoundError, GrantIssuedToAnotherAssistantError,
        RefreshTokenExpiredError,
    },
    services::secret_generator::hashed,
};
use std::time::{Duration, SystemTime};
use uuid::Uuid;

const REFRESH_TOKEN_LIFETIME: Duration = Duration::from_secs(30 * 24 * 60 * 60);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssistantConnection {
    id: Uuid,
    user: User,
    assistant_id: String,
    assistant_name: String,
    scopes: Vec<AssistantScope>,
    refresh_token_hash: String,
    refreshable_until: SystemTime,
    connected_at: SystemTime,
}

impl AssistantConnection {
    pub(crate) fn renew_refresh_token(&mut self, refresh_token: &str) {
        self.refresh_token_hash = hashed(refresh_token);
        self.refreshable_until = SystemTime::now() + REFRESH_TOKEN_LIFETIME;
    }

    pub(crate) fn ensure_refreshable(&self) -> Result<(), RefreshTokenExpiredError> {
        if SystemTime::now() > self.refreshable_until {
            Err(RefreshTokenExpiredError)
        } else {
            Ok(())
        }
    }

    pub(crate) fn ensure_issued_to(
        &self,
        assistant_id: &str,
    ) -> Result<(), GrantIssuedToAnotherAssistantError> {
        if self.assistant_id == assistant_id {
            Ok(())
        } else {
            Err(GrantIssuedToAnotherAssistantError)
        }
    }

    pub(crate) fn ensure_belongs_to(
        &self,
        user: &User,
    ) -> Result<(), AssistantConnectionNotFoundError> {
        if self.user.id == user.id {
            Ok(())
        } else {
            Err(AssistantConnectionNotFoundError)
        }
    }
}
