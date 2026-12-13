use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("scenario step not found")]
pub struct ScenarioStepNotFoundError;

impl Error for ScenarioStepNotFoundError {
    fn code(&self) -> i64 {
        20_058
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("ScenarioStepNotFound")
    }
}
