use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("domain fixture already exists")]
pub struct DomainFixtureAlreadyExistsError;

impl Error for DomainFixtureAlreadyExistsError {
    fn code(&self) -> i64 {
        20_046
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("DomainFixtureAlreadyExists")
    }
}
