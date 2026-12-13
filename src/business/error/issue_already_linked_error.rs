use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("issue already linked")]
pub struct IssueAlreadyLinkedError;

impl Error for IssueAlreadyLinkedError {
    fn code(&self) -> i64 {
        20_054
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("IssueAlreadyLinked")
    }
}
