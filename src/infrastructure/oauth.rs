mod authorization_endpoint;
mod metadata;
mod registration_endpoint;
mod token_endpoint;
mod use_case_runner;

use crate::business::services::AuthorizationServer;
use axum::{
    Router,
    routing::{get, post},
};
use jsonrpc_usecase::JsonRpcService;
use std::sync::Arc;
use use_case_runner::UseCaseRunner;

#[derive(Clone)]
struct OAuth {
    use_cases: UseCaseRunner,
    authorization_server: Arc<dyn AuthorizationServer>,
    client_url: String,
}

pub fn router(
    service: JsonRpcService,
    authorization_server: Arc<dyn AuthorizationServer>,
    client_url: String,
) -> Router {
    let oauth = OAuth {
        use_cases: UseCaseRunner::new(service),
        authorization_server,
        client_url: client_url.trim_end_matches('/').to_owned(),
    };

    Router::new()
        .route(
            "/.well-known/oauth-protected-resource",
            get(metadata::protected_resource),
        )
        .route(
            "/.well-known/oauth-protected-resource/mcp",
            get(metadata::protected_resource),
        )
        .route(
            "/.well-known/oauth-authorization-server",
            get(metadata::authorization_server),
        )
        .route("/oauth/authorize", get(authorization_endpoint::authorize))
        .route("/oauth/token", post(token_endpoint::token))
        .route("/oauth/register", post(registration_endpoint::register))
        .with_state(oauth)
}
