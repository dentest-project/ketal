use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("scenario not a background")]
pub struct ScenarioNotABackgroundError;

impl Error for ScenarioNotABackgroundError {
    fn code(&self) -> i64 {
        20_064
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("ScenarioNotABackground")
    }
}
