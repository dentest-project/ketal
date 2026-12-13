use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("feature is not live")]
pub struct FeatureNotLiveError;

impl Error for FeatureNotLiveError {
    fn code(&self) -> i64 {
        20_051
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("FeatureNotLive")
    }
}
