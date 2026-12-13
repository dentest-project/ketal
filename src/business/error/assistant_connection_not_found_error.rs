use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("assistant connection not found")]
pub struct AssistantConnectionNotFoundError;

impl Error for AssistantConnectionNotFoundError {
    fn code(&self) -> i64 {
        20_088
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("AssistantConnectionNotFound")
    }
}
