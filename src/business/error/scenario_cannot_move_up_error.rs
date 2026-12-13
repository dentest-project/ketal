use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("scenario cannot move up")]
pub struct ScenarioCannotMoveUpError;

impl Error for ScenarioCannotMoveUpError {
    fn code(&self) -> i64 {
        20_060
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("ScenarioCannotMoveUp")
    }
}
