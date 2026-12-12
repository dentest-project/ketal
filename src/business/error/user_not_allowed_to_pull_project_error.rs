use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("user not allowed to pull project")]
pub struct UserNotAllowedToPullProjectError;

impl Error for UserNotAllowedToPullProjectError {
    fn code(&self) -> i64 {
        20_021
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("UserNotAllowedToPullProject")
    }
}
