use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("step part used in scenarios")]
pub struct StepPartUsedInScenariosError;

impl Error for StepPartUsedInScenariosError {
    fn code(&self) -> i64 {
        20_040
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("StepPartUsedInScenarios")
    }
}
