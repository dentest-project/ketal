pub mod assistant_authorization_request_builder;
pub mod assistant_authorization_request_gateway;
pub mod assistant_authorization_request_presenter;

#[cfg(test)]
mod assistant_authorization_request_test_stub;

pub use assistant_authorization_request_builder::AssistantAuthorizationRequestBuilder;

use super::assistant_scope::AssistantScope;
use crate::business::error::AssistantAuthorizationRequestExpiredError;
use std::time::{Duration, SystemTime};
use url::Url;
use uuid::Uuid;

const APPROVAL_DELAY: Duration = Duration::from_secs(10 * 60);
const ACCESS_DENIED: &str = "access_denied";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssistantAuthorizationRequest {
    pub(super) id: Uuid,
    pub(super) assistant_id: String,
    pub(super) assistant_name: String,
    pub(super) redirect_uri: String,
    pub(super) state: Option<String>,
    pub(super) code_challenge: String,
    pub(super) scopes: Vec<AssistantScope>,
    requested_at: SystemTime,
}

impl AssistantAuthorizationRequest {
    pub(crate) fn ensure_awaits_approval(
        &self,
    ) -> Result<(), AssistantAuthorizationRequestExpiredError> {
        let elapsed = SystemTime::now()
            .duration_since(self.requested_at)
            .unwrap_or(Duration::ZERO);

        if elapsed > APPROVAL_DELAY {
            Err(AssistantAuthorizationRequestExpiredError)
        } else {
            Ok(())
        }
    }

    pub(crate) fn refusal(&self, issuer: &str) -> String {
        redirection(
            &self.redirect_uri,
            [("error", ACCESS_DENIED)],
            self.state.as_deref(),
            issuer,
        )
    }
}

pub(super) fn redirection<'a>(
    redirect_uri: &str,
    parameters: impl IntoIterator<Item = (&'a str, &'a str)>,
    state: Option<&str>,
    issuer: &str,
) -> String {
    let Ok(mut redirection) = Url::parse(redirect_uri) else {
        return redirect_uri.to_owned();
    };
    {
        let mut query = redirection.query_pairs_mut();
        for (name, value) in parameters {
            query.append_pair(name, value);
        }
        if let Some(state) = state {
            query.append_pair("state", state);
        }
        query.append_pair("iss", issuer);
    }

    redirection.to_string()
}
