use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("invalid pull token")]
pub struct InvalidPullTokenError;

impl Error for InvalidPullTokenError {
    fn code(&self) -> i64 {
        20_070
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("InvalidPullToken")
    }
}
