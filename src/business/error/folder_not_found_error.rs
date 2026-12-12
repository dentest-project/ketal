use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("folder not found")]
pub struct FolderNotFoundError;

impl Error for FolderNotFoundError {
    fn code(&self) -> i64 {
        20_015
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("FolderNotFound")
    }
}
