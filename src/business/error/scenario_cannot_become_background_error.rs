use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("scenario cannot become background")]
pub struct ScenarioCannotBecomeBackgroundError;

impl Error for ScenarioCannotBecomeBackgroundError {
    fn code(&self) -> i64 {
        20_063
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("ScenarioCannotBecomeBackground")
    }
}
