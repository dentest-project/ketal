use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("scenario not tagged")]
pub struct ScenarioNotTaggedError;

impl Error for ScenarioNotTaggedError {
    fn code(&self) -> i64 {
        20_068
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("ScenarioNotTagged")
    }
}
