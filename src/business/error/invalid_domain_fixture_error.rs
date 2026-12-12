use super::DomainViolation;
use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("invalid domain fixture")]
pub struct InvalidDomainFixtureError {
    violations: Vec<DomainViolation>,
}

impl InvalidDomainFixtureError {
    pub fn new(violations: Vec<DomainViolation>) -> Self {
        Self { violations }
    }
}

impl Error for InvalidDomainFixtureError {
    fn code(&self) -> i64 {
        20_047
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("InvalidDomainFixture")
    }
}
