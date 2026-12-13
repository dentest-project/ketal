use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("refresh token expired")]
pub struct RefreshTokenExpiredError;

impl Error for RefreshTokenExpiredError {
    fn code(&self) -> i64 {
        20_087
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("RefreshTokenExpired")
    }
}
