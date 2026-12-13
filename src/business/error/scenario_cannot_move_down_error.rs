use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("scenario cannot move down")]
pub struct ScenarioCannotMoveDownError;

impl Error for ScenarioCannotMoveDownError {
    fn code(&self) -> i64 {
        20_061
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("ScenarioCannotMoveDown")
    }
}
