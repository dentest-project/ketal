use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("access token not allowed to write")]
pub struct AccessTokenNotAllowedToWriteError {
    method: String,
}

impl AccessTokenNotAllowedToWriteError {
    pub fn calling(method: &str) -> Self {
        Self {
            method: method.to_owned(),
        }
    }
}

impl Error for AccessTokenNotAllowedToWriteError {
    fn code(&self) -> i64 {
        20_097
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("AccessTokenNotAllowedToWrite")
    }
}
