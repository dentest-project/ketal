use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("invalid assistant metadata")]
pub struct InvalidAssistantMetadataError;

impl Error for InvalidAssistantMetadataError {
    fn code(&self) -> i64 {
        20_073
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("InvalidAssistantMetadata")
    }
}
