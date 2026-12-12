use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("feature not found")]
pub struct FeatureNotFoundError;

impl Error for FeatureNotFoundError {
    fn code(&self) -> i64 {
        20_016
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("FeatureNotFound")
    }
}
