use super::{
    OAuth,
    use_case_runner::{UseCaseFailure, params},
};
use crate::business::error::{InvalidRedirectUriError, UnsupportedAssistantAuthenticationError};
use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use chrono::Utc;
use jsonrpc_usecase::Error;
use serde::Deserialize;
use serde_json::{Value, json};

const UNNAMED_ASSISTANT: &str = "Unnamed assistant";

#[derive(Debug, Deserialize)]
pub(super) struct ClientMetadata {
    client_name: Option<String>,
    redirect_uris: Option<Vec<String>>,
    token_endpoint_auth_method: Option<String>,
}

pub(super) async fn register(
    State(oauth): State<OAuth>,
    metadata: Result<Json<ClientMetadata>, JsonRejection>,
) -> Response {
    let Ok(Json(metadata)) = metadata else {
        return registration_error("invalid_client_metadata");
    };
    let client_name = metadata
        .client_name
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| UNNAMED_ASSISTANT.to_owned());
    let answer = oauth
        .use_cases
        .run(
            "RegisterAssistant",
            params([
                ("clientName", Some(Value::from(client_name))),
                ("redirectUris", metadata.redirect_uris.map(Value::from)),
                (
                    "tokenEndpointAuthMethod",
                    metadata.token_endpoint_auth_method.map(Value::from),
                ),
            ]),
        )
        .await;

    match answer {
        Ok(assistant) => (
            StatusCode::CREATED,
            Json(json!({
                "client_id": assistant.get("clientId"),
                "client_name": assistant.get("clientName"),
                "redirect_uris": assistant.get("redirectUris"),
                "grant_types": ["authorization_code", "refresh_token"],
                "response_types": ["code"],
                "token_endpoint_auth_method": "none",
                "client_id_issued_at": Utc::now().timestamp(),
            })),
        )
            .into_response(),
        Err(UseCaseFailure::Refused(code)) if code == InvalidRedirectUriError.code() => {
            registration_error("invalid_redirect_uri")
        }
        Err(UseCaseFailure::Refused(code))
            if code == UnsupportedAssistantAuthenticationError.code() =>
        {
            registration_error("invalid_client_metadata")
        }
        Err(UseCaseFailure::InvalidParams) => registration_error("invalid_client_metadata"),
        Err(UseCaseFailure::Refused(_) | UseCaseFailure::Unanswered) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": "server_error" })),
        )
            .into_response(),
    }
}

fn registration_error(error: &str) -> Response {
    (StatusCode::BAD_REQUEST, Json(json!({ "error": error }))).into_response()
}
