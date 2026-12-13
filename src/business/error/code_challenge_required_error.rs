use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("code challenge required")]
pub struct CodeChallengeRequiredError;

impl Error for CodeChallengeRequiredError {
    fn code(&self) -> i64 {
        20_076
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("CodeChallengeRequired")
    }
}
