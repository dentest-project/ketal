use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("issue tracker configuration not found")]
pub struct IssueTrackerConfigurationNotFoundError;

impl Error for IssueTrackerConfigurationNotFoundError {
    fn code(&self) -> i64 {
        20_031
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("IssueTrackerConfigurationNotFound")
    }
}
