use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("feature is not ready to dev")]
pub struct FeatureNotReadyToDevError;

impl Error for FeatureNotReadyToDevError {
    fn code(&self) -> i64 {
        20_050
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("FeatureNotReadyToDev")
    }
}
