use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("project needs an administrator")]
pub struct ProjectNeedsAnAdministratorError;

impl Error for ProjectNeedsAnAdministratorError {
    fn code(&self) -> i64 {
        20_032
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("ProjectNeedsAnAdministrator")
    }
}
