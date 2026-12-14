use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("access token not found")]
pub struct AccessTokenNotFoundError;

impl Error for AccessTokenNotFoundError {
    fn code(&self) -> i64 {
        20_095
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("AccessTokenNotFound")
    }
}
