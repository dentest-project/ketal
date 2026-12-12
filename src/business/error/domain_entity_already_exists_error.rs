use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("domain entity already exists")]
pub struct DomainEntityAlreadyExistsError;

impl Error for DomainEntityAlreadyExistsError {
    fn code(&self) -> i64 {
        20_042
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("DomainEntityAlreadyExists")
    }
}
