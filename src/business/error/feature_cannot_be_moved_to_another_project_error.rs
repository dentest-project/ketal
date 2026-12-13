use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("feature cannot be moved to another project")]
pub struct FeatureCannotBeMovedToAnotherProjectError;

impl Error for FeatureCannotBeMovedToAnotherProjectError {
    fn code(&self) -> i64 {
        20_056
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("FeatureCannotBeMovedToAnotherProject")
    }
}
