use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("unsupported assistant authentication")]
pub struct UnsupportedAssistantAuthenticationError;

impl Error for UnsupportedAssistantAuthenticationError {
    fn code(&self) -> i64 {
        20_089
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("UnsupportedAssistantAuthentication")
    }
}
