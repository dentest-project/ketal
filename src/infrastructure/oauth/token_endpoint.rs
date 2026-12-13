use super::{
    OAuth,
    use_case_runner::{UseCaseFailure, params},
};
use crate::business::error::{
    AuthorizationCodeExpiredError, AuthorizationCodeNotFoundError, CodeVerifierMismatchError,
    GrantIssuedToAnotherAssistantError, RedirectUriMismatchError, RefreshTokenExpiredError,
    RefreshTokenNotFoundError, UnsupportedResourceError,
};
use axum::{
    Form, Json,
    extract::{State, rejection::FormRejection},
    http::{
        HeaderValue, StatusCode,
        header::{CACHE_CONTROL, PRAGMA},
    },
    response::{IntoResponse, Response},
};
use jsonrpc_usecase::Error;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Debug, Deserialize)]
pub(super) struct TokenForm {
    grant_type: Option<String>,
    code: Option<String>,
    code_verifier: Option<String>,
    redirect_uri: Option<String>,
    client_id: Option<String>,
    refresh_token: Option<String>,
    resource: Option<String>,
}

pub(super) async fn token(
    State(oauth): State<OAuth>,
    form: Result<Form<TokenForm>, FormRejection>,
) -> Response {
    let Ok(Form(form)) = form else {
        return token_error(StatusCode::BAD_REQUEST, "invalid_request");
    };
    let answer = match form.grant_type.as_deref() {
        Some("authorization_code") => {
            oauth
                .use_cases
                .run(
                    "ExchangeAssistantAuthorizationCode",
                    params([
                        ("code", form.code.map(Value::from)),
                        ("codeVerifier", form.code_verifier.map(Value::from)),
                        ("redirectUri", form.redirect_uri.map(Value::from)),
                        ("clientId", form.client_id.map(Value::from)),
                        ("resource", form.resource.map(Value::from)),
                    ]),
                )
                .await
        }
        Some("refresh_token") => {
            oauth
                .use_cases
                .run(
                    "RefreshAssistantTokens",
                    params([
                        ("refreshToken", form.refresh_token.map(Value::from)),
                        ("clientId", form.client_id.map(Value::from)),
                        ("resource", form.resource.map(Value::from)),
                    ]),
                )
                .await
        }
        Some(_) => return token_error(StatusCode::BAD_REQUEST, "unsupported_grant_type"),
        None => return token_error(StatusCode::BAD_REQUEST, "invalid_request"),
    };

    match answer {
        Ok(tokens) => uncached(
            StatusCode::OK,
            json!({
                "access_token": tokens.get("accessToken"),
                "token_type": tokens.get("tokenType"),
                "expires_in": tokens.get("expiresIn"),
                "refresh_token": tokens.get("refreshToken"),
                "scope": tokens.get("scope"),
            }),
        ),
        Err(UseCaseFailure::Refused(code)) if code == UnsupportedResourceError.code() => {
            token_error(StatusCode::BAD_REQUEST, "invalid_target")
        }
        Err(UseCaseFailure::Refused(code)) if is_invalid_grant(code) => {
            token_error(StatusCode::BAD_REQUEST, "invalid_grant")
        }
        Err(UseCaseFailure::InvalidParams) => {
            token_error(StatusCode::BAD_REQUEST, "invalid_request")
        }
        Err(UseCaseFailure::Refused(_) | UseCaseFailure::Unanswered) => {
            token_error(StatusCode::INTERNAL_SERVER_ERROR, "server_error")
        }
    }
}

fn is_invalid_grant(code: i64) -> bool {
    [
        AuthorizationCodeNotFoundError.code(),
        AuthorizationCodeExpiredError.code(),
        GrantIssuedToAnotherAssistantError.code(),
        RedirectUriMismatchError.code(),
        CodeVerifierMismatchError.code(),
        RefreshTokenNotFoundError.code(),
        RefreshTokenExpiredError.code(),
    ]
    .contains(&code)
}

fn token_error(status: StatusCode, error: &str) -> Response {
    uncached(status, json!({ "error": error }))
}

fn uncached(status: StatusCode, body: Value) -> Response {
    (
        status,
        [
            (CACHE_CONTROL, HeaderValue::from_static("no-store")),
            (PRAGMA, HeaderValue::from_static("no-cache")),
        ],
        Json(body),
    )
        .into_response()
}
