use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("grant issued to another assistant")]
pub struct GrantIssuedToAnotherAssistantError;

impl Error for GrantIssuedToAnotherAssistantError {
    fn code(&self) -> i64 {
        20_083
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("GrantIssuedToAnotherAssistant")
    }
}
