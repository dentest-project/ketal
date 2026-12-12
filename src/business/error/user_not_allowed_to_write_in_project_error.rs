use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("user not allowed to write in project")]
pub struct UserNotAllowedToWriteInProjectError;

impl Error for UserNotAllowedToWriteInProjectError {
    fn code(&self) -> i64 {
        20_018
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("UserNotAllowedToWriteInProject")
    }
}
