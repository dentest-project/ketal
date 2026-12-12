use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct ResetPasswordInput {
    #[transform(trim)]
    #[validate(length(min = 1, max = 50))]
    pub code: String,

    #[transform(trim)]
    #[validate(length(min = 8, max = 100))]
    pub password: String,
}
