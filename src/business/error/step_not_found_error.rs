use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("step not found")]
pub struct StepNotFoundError;

impl Error for StepNotFoundError {
    fn code(&self) -> i64 {
        20_038
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("StepNotFound")
    }
}
