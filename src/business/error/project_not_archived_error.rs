use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("project not archived")]
pub struct ProjectNotArchivedError;

impl Error for ProjectNotArchivedError {
    fn code(&self) -> i64 {
        20_036
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("ProjectNotArchived")
    }
}
