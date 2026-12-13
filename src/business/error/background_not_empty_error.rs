use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("background not empty")]
pub struct BackgroundNotEmptyError;

impl Error for BackgroundNotEmptyError {
    fn code(&self) -> i64 {
        20_065
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("BackgroundNotEmpty")
    }
}
