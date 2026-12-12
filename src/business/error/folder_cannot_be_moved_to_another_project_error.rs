use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("folder cannot be moved to another project")]
pub struct FolderCannotBeMovedToAnotherProjectError;

impl Error for FolderCannotBeMovedToAnotherProjectError {
    fn code(&self) -> i64 {
        20_030
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("FolderCannotBeMovedToAnotherProject")
    }
}
