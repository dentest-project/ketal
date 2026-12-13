#![cfg(test)]

use super::{AssistantAccessGrant, AssistantAccessToken, AssistantAccessTokens};
use crate::business::error::TokenGeneratorError;
use std::{collections::HashMap, sync::Mutex};

const LIFETIME_SECONDS: u64 = 3600;

#[derive(Default)]
pub(crate) struct FakeAssistantAccessTokens {
    grants: Mutex<HashMap<String, AssistantAccessGrant>>,
}

impl AssistantAccessTokens for FakeAssistantAccessTokens {
    fn issue(
        &self,
        grant: &AssistantAccessGrant,
    ) -> Result<AssistantAccessToken, TokenGeneratorError> {
        let mut grants = self
            .grants
            .lock()
            .map_err(|error| TokenGeneratorError::new(error.to_string()))?;
        let token = format!("access-token-{}", grants.len() + 1);
        grants.insert(token.clone(), grant.clone());

        Ok(AssistantAccessToken {
            token,
            expires_in: LIFETIME_SECONDS,
        })
    }

    fn read(&self, token: &str) -> Option<AssistantAccessGrant> {
        self.grants.lock().ok()?.get(token).cloned()
    }
}
