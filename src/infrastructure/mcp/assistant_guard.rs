use super::tool_catalogue::ToolCatalogue;
use crate::{
    business::{entities::assistant_scope::AssistantScope, services::AuthorizationServer},
    infrastructure::auth::AssistantAccess,
};
use axum::{
    body::{Body, to_bytes},
    extract::{Request, State},
    http::{
        HeaderMap, HeaderValue, StatusCode,
        header::{AUTHORIZATION, WWW_AUTHENTICATE},
    },
    middleware::Next,
    response::{IntoResponse, Response},
};
use serde_json::Value;
use std::sync::Arc;

const LARGEST_REQUEST: usize = 4 * 1024 * 1024;
const ALL_SCOPES: [AssistantScope; 2] = [AssistantScope::Read, AssistantScope::Write];

#[derive(Clone)]
pub(super) struct AssistantGuard {
    access: AssistantAccess,
    authorization_server: Arc<dyn AuthorizationServer>,
    catalogue: Arc<ToolCatalogue>,
}

#[derive(Clone, Debug)]
pub(super) struct GrantedScopes(pub(super) Vec<AssistantScope>);

impl AssistantGuard {
    pub(super) fn new(
        access: AssistantAccess,
        authorization_server: Arc<dyn AuthorizationServer>,
        catalogue: Arc<ToolCatalogue>,
    ) -> Self {
        Self {
            access,
            authorization_server,
            catalogue,
        }
    }

    fn challenge(&self, status: StatusCode, error: Option<&str>) -> Response {
        let error = error
            .map(|error| format!("error=\"{error}\", "))
            .unwrap_or_default();
        let challenge = format!(
            "Bearer {error}resource_metadata=\"{}/.well-known/oauth-protected-resource/mcp\", scope=\"{}\"",
            self.authorization_server.issuer(),
            AssistantScope::spelled(&ALL_SCOPES),
        );
        match HeaderValue::from_str(&challenge) {
            Ok(challenge) => (status, [(WWW_AUTHENTICATE, challenge)]).into_response(),
            Err(_) => status.into_response(),
        }
    }
}

pub(super) async fn guard(
    State(guard): State<AssistantGuard>,
    request: Request,
    next: Next,
) -> Response {
    let Some(token) = bearer_token(request.headers()) else {
        return guard.challenge(StatusCode::UNAUTHORIZED, None);
    };
    let Some(grant) = guard.access.granted_by(token).await else {
        return guard.challenge(StatusCode::UNAUTHORIZED, Some("invalid_token"));
    };
    let (mut parts, body) = request.into_parts();
    let Ok(body) = to_bytes(body, LARGEST_REQUEST).await else {
        return StatusCode::PAYLOAD_TOO_LARGE.into_response();
    };
    let called_tools = serde_json::from_slice::<Value>(&body)
        .map(|message| called_tools(&message))
        .unwrap_or_default();
    if called_tools
        .iter()
        .any(|tool| !guard.catalogue.is_granted_by(tool, &grant.scopes))
    {
        return guard.challenge(StatusCode::FORBIDDEN, Some("insufficient_scope"));
    }
    parts.extensions.insert(GrantedScopes(grant.scopes));

    next.run(Request::from_parts(parts, Body::from(body))).await
}

fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    let mut parts = headers
        .get(AUTHORIZATION)?
        .to_str()
        .ok()?
        .split_whitespace();
    let scheme = parts.next()?;
    let token = parts.next()?;

    (parts.next().is_none() && scheme.eq_ignore_ascii_case("bearer")).then_some(token)
}

fn called_tools(message: &Value) -> Vec<String> {
    match message {
        Value::Array(messages) => messages.iter().flat_map(called_tools).collect(),
        message if message.get("method").and_then(Value::as_str) == Some("tools/call") => message
            .pointer("/params/name")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .into_iter()
            .collect(),
        _ => Vec::new(),
    }
}
