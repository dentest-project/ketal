use super::{FeatureFollowing, FeatureNews};
use crate::infrastructure::{auth::AccessTokenGate, rpc::request_headers};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{
        IntoResponse, Response,
        sse::{Event, KeepAlive, Sse},
    },
    routing::get,
};
use futures_util::stream;
use serde_json::Value;
use std::convert::Infallible;
use uuid::Uuid;

const FEATURE_NOT_FOUND: i64 = 20_016;
const USER_NOT_ALLOWED_TO_READ_PROJECT: i64 = 20_017;
const ACCESS_DENIED: i64 = -32_001;
const INVALID_PARAMS: i64 = -32_602;

pub fn router(service: AccessTokenGate) -> Router {
    Router::new()
        .route("/features/{feature_id}/changes", get(follow))
        .with_state(service)
}

async fn follow(
    State(service): State<AccessTokenGate>,
    Path(feature_id): Path<Uuid>,
    headers: HeaderMap,
) -> Response {
    match FeatureFollowing::start(service, request_headers(&headers), feature_id).await {
        Err(error) => (status_of(&error), Json(error)).into_response(),
        Ok((following, first)) => {
            let news = stream::unfold((Some(first), following), |(first, mut following)| async {
                let news = match first {
                    Some(news) => news,
                    None => following.next().await?,
                };

                Some((Ok::<_, Infallible>(event_of(&news)), (None, following)))
            });

            (
                [("x-accel-buffering", "no")],
                Sse::new(news).keep_alive(KeepAlive::default()),
            )
                .into_response()
        }
    }
}

fn event_of(news: &FeatureNews) -> Event {
    Event::default()
        .event(news.name())
        .data(news.data().to_string())
}

fn status_of(error: &Value) -> StatusCode {
    match error.get("code").and_then(Value::as_i64) {
        Some(FEATURE_NOT_FOUND) => StatusCode::NOT_FOUND,
        Some(USER_NOT_ALLOWED_TO_READ_PROJECT) => StatusCode::FORBIDDEN,
        Some(ACCESS_DENIED) => StatusCode::UNAUTHORIZED,
        Some(INVALID_PARAMS) => StatusCode::BAD_REQUEST,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    }
}
