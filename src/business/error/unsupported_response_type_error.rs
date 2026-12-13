use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("unsupported response type")]
pub struct UnsupportedResponseTypeError;

impl Error for UnsupportedResponseTypeError {
    fn code(&self) -> i64 {
        20_075
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("UnsupportedResponseType")
    }
}
