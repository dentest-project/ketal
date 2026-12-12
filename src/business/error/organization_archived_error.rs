use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("organization archived")]
pub struct OrganizationArchivedError;

impl Error for OrganizationArchivedError {
    fn code(&self) -> i64 {
        20_035
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("OrganizationArchived")
    }
}
