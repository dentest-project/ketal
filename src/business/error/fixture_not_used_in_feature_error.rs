use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("fixture not used in feature")]
pub struct FixtureNotUsedInFeatureError;

impl Error for FixtureNotUsedInFeatureError {
    fn code(&self) -> i64 {
        20_092
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("FixtureNotUsedInFeature")
    }
}
