use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("user already part of project")]
pub struct UserAlreadyPartOfProjectError;

impl Error for UserAlreadyPartOfProjectError {
    fn code(&self) -> i64 {
        20_025
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("UserAlreadyPartOfProject")
    }
}
