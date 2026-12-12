use super::DomainViolation;
use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("invalid domain entity")]
pub struct InvalidDomainEntityError {
    violations: Vec<DomainViolation>,
}

impl InvalidDomainEntityError {
    pub fn new(violations: Vec<DomainViolation>) -> Self {
        Self { violations }
    }
}

impl Error for InvalidDomainEntityError {
    fn code(&self) -> i64 {
        20_043
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("InvalidDomainEntity")
    }
}
