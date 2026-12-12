use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("feature already exists")]
pub struct FeatureAlreadyExistsError;

impl Error for FeatureAlreadyExistsError {
    fn code(&self) -> i64 {
        20_024
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("FeatureAlreadyExists")
    }
}
