use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("step adverb not allowed")]
pub struct StepAdverbNotAllowedError;

impl Error for StepAdverbNotAllowedError {
    fn code(&self) -> i64 {
        20_069
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("StepAdverbNotAllowed")
    }
}
