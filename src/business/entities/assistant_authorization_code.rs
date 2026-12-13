pub mod assistant_authorization_code_builder;
pub mod assistant_authorization_code_gateway;

#[cfg(test)]
mod assistant_authorization_code_test_stub;

pub use assistant_authorization_code_builder::AssistantAuthorizationCodeBuilder;

use super::{
    assistant_authorization_request::redirection, assistant_scope::AssistantScope, user::User,
};
use crate::business::error::{
    AuthorizationCodeExpiredError, CodeVerifierMismatchError, GrantIssuedToAnotherAssistantError,
    RedirectUriMismatchError,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use sha2::{Digest, Sha256};
use std::time::{Duration, SystemTime};
use uuid::Uuid;

const REDEMPTION_DELAY: Duration = Duration::from_secs(5 * 60);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssistantAuthorizationCode {
    id: Uuid,
    code_hash: String,
    pub(super) user: User,
    pub(super) assistant_id: String,
    pub(super) assistant_name: String,
    redirect_uri: String,
    state: Option<String>,
    code_challenge: String,
    pub(super) scopes: Vec<AssistantScope>,
    issued_at: SystemTime,
}

impl AssistantAuthorizationCode {
    pub(crate) fn redirection_with(&self, code: &str, issuer: &str) -> String {
        redirection(
            &self.redirect_uri,
            [("code", code)],
            self.state.as_deref(),
            issuer,
        )
    }

    pub(crate) fn ensure_still_valid(&self) -> Result<(), AuthorizationCodeExpiredError> {
        let elapsed = SystemTime::now()
            .duration_since(self.issued_at)
            .unwrap_or(Duration::ZERO);

        if elapsed > REDEMPTION_DELAY {
            Err(AuthorizationCodeExpiredError)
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

    pub(crate) fn ensure_redirects_to(
        &self,
        redirect_uri: &str,
    ) -> Result<(), RedirectUriMismatchError> {
        if self.redirect_uri == redirect_uri {
            Ok(())
        } else {
            Err(RedirectUriMismatchError)
        }
    }

    pub(crate) fn ensure_verified_by(
        &self,
        code_verifier: &str,
    ) -> Result<(), CodeVerifierMismatchError> {
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(code_verifier.as_bytes()));

        if challenge == self.code_challenge {
            Ok(())
        } else {
            Err(CodeVerifierMismatchError)
        }
    }
}
