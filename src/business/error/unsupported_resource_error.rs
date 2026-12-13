use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("unsupported resource")]
pub struct UnsupportedResourceError;

impl Error for UnsupportedResourceError {
    fn code(&self) -> i64 {
        20_078
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("UnsupportedResource")
    }
}
