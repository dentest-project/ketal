use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("fixture not suited to parameter")]
pub struct FixtureNotSuitedToParameterError;

impl Error for FixtureNotSuitedToParameterError {
    fn code(&self) -> i64 {
        20_094
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("FixtureNotSuitedToParameter")
    }
}
