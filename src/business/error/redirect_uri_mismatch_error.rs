use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("redirect uri mismatch")]
pub struct RedirectUriMismatchError;

impl Error for RedirectUriMismatchError {
    fn code(&self) -> i64 {
        20_084
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("RedirectUriMismatch")
    }
}
