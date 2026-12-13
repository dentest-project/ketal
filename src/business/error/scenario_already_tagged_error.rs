use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("scenario already tagged")]
pub struct ScenarioAlreadyTaggedError;

impl Error for ScenarioAlreadyTaggedError {
    fn code(&self) -> i64 {
        20_067
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("ScenarioAlreadyTagged")
    }
}
