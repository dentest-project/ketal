use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("refresh token not found")]
pub struct RefreshTokenNotFoundError;

impl Error for RefreshTokenNotFoundError {
    fn code(&self) -> i64 {
        20_086
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("RefreshTokenNotFound")
    }
}
