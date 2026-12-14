use super::AccessToken;
use crate::business::{
    RequestContext,
    usecases::outputs::access_token::{
        AccessTokenListOutput, AccessTokenOutput, CreatedAccessTokenOutput,
    },
};
use chrono::{DateTime, SecondsFormat, Utc};
use std::time::SystemTime;

impl From<&AccessToken> for AccessTokenOutput {
    fn from(access_token: &AccessToken) -> Self {
        Self {
            id: access_token.id.to_string(),
            name: access_token.name.clone(),
            scopes: access_token.scopes.clone(),
            created_at: dated(access_token.created_at),
            expires_at: access_token.expires_at.map(dated),
            last_used_at: access_token.last_used_at.map(dated),
        }
    }
}

impl From<&[AccessToken]> for AccessTokenListOutput {
    fn from(access_tokens: &[AccessToken]) -> Self {
        Self(access_tokens.iter().map(AccessTokenOutput::from).collect())
    }
}

impl From<(&AccessToken, String)> for CreatedAccessTokenOutput {
    fn from((access_token, token): (&AccessToken, String)) -> Self {
        Self {
            access_token: access_token.into(),
            token,
        }
    }
}

impl From<&AccessToken> for RequestContext {
    fn from(access_token: &AccessToken) -> Self {
        Self {
            user: Some(access_token.user.clone()),
            access_token_scopes: Some(access_token.scopes.clone()),
        }
    }
}

fn dated(time: SystemTime) -> String {
    DateTime::<Utc>::from(time).to_rfc3339_opts(SecondsFormat::Secs, true)
}
