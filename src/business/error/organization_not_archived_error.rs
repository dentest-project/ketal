use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("organization not archived")]
pub struct OrganizationNotArchivedError;

impl Error for OrganizationNotArchivedError {
    fn code(&self) -> i64 {
        20_037
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("OrganizationNotArchived")
    }
}
