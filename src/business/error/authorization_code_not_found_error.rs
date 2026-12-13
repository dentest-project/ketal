use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("authorization code not found")]
pub struct AuthorizationCodeNotFoundError;

impl Error for AuthorizationCodeNotFoundError {
    fn code(&self) -> i64 {
        20_081
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("AuthorizationCodeNotFound")
    }
}
