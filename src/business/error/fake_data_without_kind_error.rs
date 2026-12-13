use jsonrpc_usecase::Error;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Debug, Default, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("fake data without kind")]
pub struct FakeDataWithoutKindError;

impl Error for FakeDataWithoutKindError {
    fn code(&self) -> i64 {
        20_090
    }

    fn message(&self) -> Cow<'static, str> {
        Cow::Borrowed("FakeDataWithoutKind")
    }
}
