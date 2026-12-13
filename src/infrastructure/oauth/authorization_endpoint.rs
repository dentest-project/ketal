use super::{
    OAuth,
    use_case_runner::{UseCaseFailure, params},
};
use crate::business::error::{
    CodeChallengeRequiredError, UnsupportedResourceError, UnsupportedResponseTypeError,
    UnsupportedScopeError,
};
use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
};
use jsonrpc_usecase::Error;
use serde::Deserialize;
use serde_json::Value;
use url::Url;

#[derive(Debug, Deserialize)]
pub(super) struct AuthorizationQuery {
    client_id: Option<String>,
    redirect_uri: Option<String>,
    response_type: Option<String>,
    code_challenge: Option<String>,
    code_challenge_method: Option<String>,
    scope: Option<String>,
    state: Option<String>,
    resource: Option<String>,
}

pub(super) async fn authorize(
    State(oauth): State<OAuth>,
    Query(query): Query<AuthorizationQuery>,
) -> Response {
    let answer = oauth
        .use_cases
        .run(
            "RequestAssistantAuthorization",
            params([
                ("clientId", query.client_id.clone().map(Value::from)),
                ("redirectUri", query.redirect_uri.clone().map(Value::from)),
                ("responseType", query.response_type.clone().map(Value::from)),
                (
                    "codeChallenge",
                    query.code_challenge.clone().map(Value::from),
                ),
                (
                    "codeChallengeMethod",
                    query.code_challenge_method.clone().map(Value::from),
                ),
                ("scope", query.scope.clone().map(Value::from)),
                ("state", query.state.clone().map(Value::from)),
                ("resource", query.resource.clone().map(Value::from)),
            ]),
        )
        .await;

    match answer {
        Ok(request) => match request.get("id").and_then(Value::as_str) {
            Some(id) => Redirect::to(&format!("{}/assistants/authorize/{id}", oauth.client_url))
                .into_response(),
            None => failure_page(StatusCode::INTERNAL_SERVER_ERROR),
        },
        Err(UseCaseFailure::Refused(code)) => match redirected_error(code) {
            Some(error) => refusal(&oauth, &query, error),
            None => failure_page(StatusCode::BAD_REQUEST),
        },
        Err(UseCaseFailure::InvalidParams) => failure_page(StatusCode::BAD_REQUEST),
        Err(UseCaseFailure::Unanswered) => failure_page(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

fn redirected_error(code: i64) -> Option<&'static str> {
    [
        (
            UnsupportedResponseTypeError.code(),
            "unsupported_response_type",
        ),
        (CodeChallengeRequiredError.code(), "invalid_request"),
        (UnsupportedScopeError.code(), "invalid_scope"),
        (UnsupportedResourceError.code(), "invalid_target"),
    ]
    .into_iter()
    .find_map(|(refused, error)| (refused == code).then_some(error))
}

fn refusal(oauth: &OAuth, query: &AuthorizationQuery, error: &str) -> Response {
    let Some(Ok(mut redirection)) = query.redirect_uri.as_deref().map(Url::parse) else {
        return failure_page(StatusCode::BAD_REQUEST);
    };
    {
        let mut parameters = redirection.query_pairs_mut();
        parameters.append_pair("error", error);
        if let Some(state) = &query.state {
            parameters.append_pair("state", state);
        }
        parameters.append_pair("iss", &oauth.authorization_server.issuer());
    }

    Redirect::to(redirection.as_str()).into_response()
}

fn failure_page(status: StatusCode) -> Response {
    let explanation = match status {
        StatusCode::BAD_REQUEST => {
            "This assistant asked to connect to Dentest in a way Dentest cannot accept."
        }
        _ => "Dentest could not handle this connection request. Please try again later.",
    };

    (status, explanation).into_response()
}
