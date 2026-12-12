use super::DomainViolation;
use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("incompatible domain schema")]
pub struct IncompatibleDomainSchemaError {
    fixture: String,
    violations: Vec<DomainViolation>,
}

impl IncompatibleDomainSchemaError {
    pub fn new(fixture: String, violations: Vec<DomainViolation>) -> Self {
        Self {
            fixture,
            violations,
        }
    }
}

impl Error for IncompatibleDomainSchemaError {
    fn code(&self) -> i64 {
        20_044
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("IncompatibleDomainSchema")
    }
}
