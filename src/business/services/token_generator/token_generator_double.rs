#![cfg(test)]

use super::{TokenGenerator, TokenGeneratorResult, TokenSubject};
use crate::business::{entities::user::User, error::TokenGeneratorError};
use std::sync::Mutex;

pub(crate) struct TokenGeneratorDouble {
    token: String,
    received_subjects: Mutex<Vec<TokenSubject>>,
}

impl TokenGeneratorDouble {
    pub(crate) fn new(token: impl Into<String>) -> Self {
        Self {
            token: token.into(),
            received_subjects: Mutex::new(Vec::new()),
        }
    }

    pub(crate) fn received_usernames(&self) -> Vec<String> {
        self.received_subjects
            .lock()
            .map(|subjects| {
                subjects
                    .iter()
                    .map(|subject| subject.username.clone())
                    .collect()
            })
            .unwrap_or_default()
    }
}

impl TokenGenerator for TokenGeneratorDouble {
    fn generate_for(&self, user: &User) -> TokenGeneratorResult<String> {
        self.received_subjects
            .lock()
            .map_err(|error| TokenGeneratorError::new(error.to_string()))?
            .push(TokenSubject::from(user));

        Ok(self.token.clone())
    }
}
