use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("issue not found")]
pub struct IssueNotFoundError;

impl Error for IssueNotFoundError {
    fn code(&self) -> i64 {
        20_055
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("IssueNotFound")
    }
}
