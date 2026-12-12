use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("user not part of organization")]
pub struct UserNotPartOfOrganizationError;

impl Error for UserNotPartOfOrganizationError {
    fn code(&self) -> i64 {
        20_026
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("UserNotPartOfOrganization")
    }
}
