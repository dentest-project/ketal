use super::AssistantConnection;
use crate::business::{
    entities::assistant_scope::AssistantScope,
    services::{
        AssistantAccessToken, assistant_access_tokens::AssistantAccessGrant,
        token_generator::TokenSubject,
    },
    usecases::outputs::assistant::{
        AssistantConnectionListOutput, AssistantConnectionOutput, AssistantTokensOutput,
    },
};

const BEARER: &str = "Bearer";
use chrono::{DateTime, SecondsFormat, Utc};

impl From<&AssistantConnection> for AssistantConnectionOutput {
    fn from(connection: &AssistantConnection) -> Self {
        Self {
            id: connection.id.to_string(),
            assistant_id: connection.assistant_id.clone(),
            assistant_name: connection.assistant_name.clone(),
            scopes: connection.scopes.clone(),
            connected_at: DateTime::<Utc>::from(connection.connected_at)
                .to_rfc3339_opts(SecondsFormat::Secs, true),
        }
    }
}

impl From<&[AssistantConnection]> for AssistantConnectionListOutput {
    fn from(connections: &[AssistantConnection]) -> Self {
        Self(
            connections
                .iter()
                .map(AssistantConnectionOutput::from)
                .collect(),
        )
    }
}

impl From<&AssistantConnection> for AssistantAccessGrant {
    fn from(connection: &AssistantConnection) -> Self {
        Self {
            connection_id: connection.id,
            username: TokenSubject::from(&connection.user).username,
            assistant_id: connection.assistant_id.clone(),
            scopes: connection.scopes.clone(),
        }
    }
}

impl From<(&AssistantConnection, AssistantAccessToken, String)> for AssistantTokensOutput {
    fn from(
        (connection, access_token, refresh_token): (
            &AssistantConnection,
            AssistantAccessToken,
            String,
        ),
    ) -> Self {
        Self {
            access_token: access_token.token,
            token_type: BEARER.to_owned(),
            expires_in: access_token.expires_in,
            refresh_token,
            scope: AssistantScope::spelled(&connection.scopes),
        }
    }
}
