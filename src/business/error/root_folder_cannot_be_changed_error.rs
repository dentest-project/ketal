use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("root folder cannot be changed")]
pub struct RootFolderCannotBeChangedError;

impl Error for RootFolderCannotBeChangedError {
    fn code(&self) -> i64 {
        20_028
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("RootFolderCannotBeChanged")
    }
}
