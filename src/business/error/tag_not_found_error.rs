use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("tag not found")]
pub struct TagNotFoundError;

impl Error for TagNotFoundError {
    fn code(&self) -> i64 {
        20_039
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("TagNotFound")
    }
}
