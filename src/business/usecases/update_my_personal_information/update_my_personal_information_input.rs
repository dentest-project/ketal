use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct UpdateMyPersonalInformationInput {
    #[transform(trim)]
    #[validate(length(min = 1, max = 50))]
    pub username: String,

    #[transform(trim)]
    #[validate(length(min = 1, max = 255))]
    pub email: String,

    #[transform(trim)]
    #[validate(length(min = 8, max = 64))]
    pub password: Option<String>,
}
