use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("access token cannot manage account")]
pub struct AccessTokenCannotManageAccountError {
    method: String,
}

impl AccessTokenCannotManageAccountError {
    pub fn calling(method: &str) -> Self {
        Self {
            method: method.to_owned(),
        }
    }
}

impl Error for AccessTokenCannotManageAccountError {
    fn code(&self) -> i64 {
        20_096
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("AccessTokenCannotManageAccount")
    }
}
