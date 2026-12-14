use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("fixture element not found")]
pub struct FixtureElementNotFoundError;

impl Error for FixtureElementNotFoundError {
    fn code(&self) -> i64 {
        20_091
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("FixtureElementNotFound")
    }
}
