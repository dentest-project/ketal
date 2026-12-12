use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("folder cannot be moved into itself")]
pub struct FolderCannotBeMovedIntoItselfError;

impl Error for FolderCannotBeMovedIntoItselfError {
    fn code(&self) -> i64 {
        20_029
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("FolderCannotBeMovedIntoItself")
    }
}
