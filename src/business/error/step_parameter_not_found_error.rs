use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("step parameter not found")]
pub struct StepParameterNotFoundError;

impl Error for StepParameterNotFoundError {
    fn code(&self) -> i64 {
        20_059
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("StepParameterNotFound")
    }
}
