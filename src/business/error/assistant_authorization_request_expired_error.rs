use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("assistant authorization request expired")]
pub struct AssistantAuthorizationRequestExpiredError;

impl Error for AssistantAuthorizationRequestExpiredError {
    fn code(&self) -> i64 {
        20_080
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("AssistantAuthorizationRequestExpired")
    }
}
