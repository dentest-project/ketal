use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("fixture already used in feature")]
pub struct FixtureAlreadyUsedInFeatureError;

impl Error for FixtureAlreadyUsedInFeatureError {
    fn code(&self) -> i64 {
        20_093
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("FixtureAlreadyUsedInFeature")
    }
}
