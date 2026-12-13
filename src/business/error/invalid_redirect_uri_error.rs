use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("invalid redirect uri")]
pub struct InvalidRedirectUriError;

impl Error for InvalidRedirectUriError {
    fn code(&self) -> i64 {
        20_074
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("InvalidRedirectUri")
    }
}
