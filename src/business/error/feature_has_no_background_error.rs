use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("feature has no background")]
pub struct FeatureHasNoBackgroundError;

impl Error for FeatureHasNoBackgroundError {
    fn code(&self) -> i64 {
        20_066
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("FeatureHasNoBackground")
    }
}
