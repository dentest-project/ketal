use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct SearchUsersInput {
    #[transform(trim)]
    #[validate(length(max = 255))]
    pub search: String,
}
