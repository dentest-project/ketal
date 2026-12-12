use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("project already exists")]
pub struct ProjectAlreadyExistsError;

impl Error for ProjectAlreadyExistsError {
    fn code(&self) -> i64 {
        20_022
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("ProjectAlreadyExists")
    }
}
