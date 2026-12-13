use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("scenario not found")]
pub struct ScenarioNotFoundError;

impl Error for ScenarioNotFoundError {
    fn code(&self) -> i64 {
        20_057
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("ScenarioNotFound")
    }
}
