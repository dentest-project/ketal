use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("organization needs an administrator")]
pub struct OrganizationNeedsAnAdministratorError;

impl Error for OrganizationNeedsAnAdministratorError {
    fn code(&self) -> i64 {
        20_033
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("OrganizationNeedsAnAdministrator")
    }
}
