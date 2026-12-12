use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("project not found")]
pub struct ProjectNotFoundError;

impl Error for ProjectNotFoundError {
    fn code(&self) -> i64 {
        20_014
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("ProjectNotFound")
    }
}
