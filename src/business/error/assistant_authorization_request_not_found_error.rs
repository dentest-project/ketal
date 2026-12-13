use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("assistant authorization request not found")]
pub struct AssistantAuthorizationRequestNotFoundError;

impl Error for AssistantAuthorizationRequestNotFoundError {
    fn code(&self) -> i64 {
        20_079
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("AssistantAuthorizationRequestNotFound")
    }
}
