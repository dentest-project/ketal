use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("feature already tagged")]
pub struct FeatureAlreadyTaggedError;

impl Error for FeatureAlreadyTaggedError {
    fn code(&self) -> i64 {
        20_052
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("FeatureAlreadyTagged")
    }
}
