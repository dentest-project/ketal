use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("feature is not a draft")]
pub struct FeatureNotDraftError;

impl Error for FeatureNotDraftError {
    fn code(&self) -> i64 {
        20_049
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("FeatureNotDraft")
    }
}
