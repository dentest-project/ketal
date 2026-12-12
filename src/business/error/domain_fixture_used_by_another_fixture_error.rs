use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("domain fixture used by another fixture")]
pub struct DomainFixtureUsedByAnotherFixtureError;

impl Error for DomainFixtureUsedByAnotherFixtureError {
    fn code(&self) -> i64 {
        20_048
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("DomainFixtureUsedByAnotherFixture")
    }
}
