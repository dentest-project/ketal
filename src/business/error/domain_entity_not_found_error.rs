use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("domain entity not found")]
pub struct DomainEntityNotFoundError;

impl Error for DomainEntityNotFoundError {
    fn code(&self) -> i64 {
        20_041
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("DomainEntityNotFound")
    }
}
