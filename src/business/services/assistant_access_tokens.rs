#[cfg(test)]
pub mod fake_assistant_access_tokens;

#[cfg(test)]
pub(crate) use fake_assistant_access_tokens::FakeAssistantAccessTokens;

use crate::business::{entities::assistant_scope::AssistantScope, error::TokenGeneratorError};
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssistantAccessGrant {
    pub connection_id: Uuid,
    pub username: String,
    pub assistant_id: String,
    pub scopes: Vec<AssistantScope>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssistantAccessToken {
    pub token: String,
    pub expires_in: u64,
}

pub trait AssistantAccessTokens: Send + Sync {
    fn issue(
        &self,
        grant: &AssistantAccessGrant,
    ) -> Result<AssistantAccessToken, TokenGeneratorError>;
    fn read(&self, token: &str) -> Option<AssistantAccessGrant>;
}
