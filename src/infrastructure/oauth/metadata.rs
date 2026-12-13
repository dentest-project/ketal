use super::OAuth;
use crate::business::entities::assistant_scope::AssistantScope;
use axum::{Json, extract::State};
use serde_json::{Value, json};

const SCOPES: [AssistantScope; 2] = [AssistantScope::Read, AssistantScope::Write];

pub(super) async fn protected_resource(State(oauth): State<OAuth>) -> Json<Value> {
    Json(json!({
        "resource": oauth.authorization_server.protected_resource(),
        "authorization_servers": [oauth.authorization_server.issuer()],
        "scopes_supported": SCOPES.map(AssistantScope::name),
        "bearer_methods_supported": ["header"],
        "resource_name": "Dentest",
    }))
}

pub(super) async fn authorization_server(State(oauth): State<OAuth>) -> Json<Value> {
    let issuer = oauth.authorization_server.issuer();

    Json(json!({
        "issuer": issuer,
        "authorization_endpoint": format!("{issuer}/oauth/authorize"),
        "token_endpoint": format!("{issuer}/oauth/token"),
        "registration_endpoint": format!("{issuer}/oauth/register"),
        "scopes_supported": SCOPES.map(AssistantScope::name),
        "response_types_supported": ["code"],
        "grant_types_supported": ["authorization_code", "refresh_token"],
        "code_challenge_methods_supported": ["S256"],
        "token_endpoint_auth_methods_supported": ["none"],
        "client_id_metadata_document_supported": true,
        "authorization_response_iss_parameter_supported": true,
    }))
}
