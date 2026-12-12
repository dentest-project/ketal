use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("user not allowed to read project")]
pub struct UserNotAllowedToReadProjectError;

impl Error for UserNotAllowedToReadProjectError {
    fn code(&self) -> i64 {
        20_017
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("UserNotAllowedToReadProject")
    }
}
