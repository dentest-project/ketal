use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("feature cannot copy its own background")]
pub struct FeatureCannotCopyItsOwnBackgroundError;

impl Error for FeatureCannotCopyItsOwnBackgroundError {
    fn code(&self) -> i64 {
        20_098
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("FeatureCannotCopyItsOwnBackground")
    }
}
