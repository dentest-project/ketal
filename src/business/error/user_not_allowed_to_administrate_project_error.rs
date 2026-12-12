use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("user not allowed to administrate project")]
pub struct UserNotAllowedToAdministrateProjectError;

impl Error for UserNotAllowedToAdministrateProjectError {
    fn code(&self) -> i64 {
        20_019
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("UserNotAllowedToAdministrateProject")
    }
}
