use crate::infrastructure::auth::AccessTokenGate;
use axum::{
    Router,
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode, header::CONTENT_TYPE},
    response::{IntoResponse, Response},
    routing::post,
};
use jsonrpc_usecase::RequestHeaders;

pub fn router(gate: AccessTokenGate) -> Router {
    let endpoint = gate.endpoint().to_owned();

    Router::new()
        .route(&endpoint, post(handle))
        .with_state(gate)
}

async fn handle(State(gate): State<AccessTokenGate>, headers: HeaderMap, body: Bytes) -> Response {
    let body = String::from_utf8_lossy(&body);

    match gate
        .handle_json_with_headers(&body, request_headers(&headers))
        .await
    {
        Some(response) => ([(CONTENT_TYPE, "application/json")], response).into_response(),
        None => StatusCode::NO_CONTENT.into_response(),
    }
}

pub(crate) fn request_headers(headers: &HeaderMap) -> RequestHeaders {
    RequestHeaders::new(headers.iter().filter_map(|(name, value)| {
        value
            .to_str()
            .ok()
            .map(|value| (name.as_str(), value.to_owned()))
    }))
}
