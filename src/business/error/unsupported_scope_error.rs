use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("unsupported scope")]
pub struct UnsupportedScopeError;

impl Error for UnsupportedScopeError {
    fn code(&self) -> i64 {
        20_077
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("UnsupportedScope")
    }
}
