use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("user not part of project")]
pub struct UserNotPartOfProjectError;

impl Error for UserNotPartOfProjectError {
    fn code(&self) -> i64 {
        20_027
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("UserNotPartOfProject")
    }
}
