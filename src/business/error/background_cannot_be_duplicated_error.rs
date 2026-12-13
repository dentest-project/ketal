use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("background cannot be duplicated")]
pub struct BackgroundCannotBeDuplicatedError;

impl Error for BackgroundCannotBeDuplicatedError {
    fn code(&self) -> i64 {
        20_062
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("BackgroundCannotBeDuplicated")
    }
}
