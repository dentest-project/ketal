use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("user not allowed to create project in organization")]
pub struct UserNotAllowedToCreateProjectInOrganizationError;

impl Error for UserNotAllowedToCreateProjectInOrganizationError {
    fn code(&self) -> i64 {
        20_020
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("UserNotAllowedToCreateProjectInOrganization")
    }
}
