use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct ExchangeAssistantAuthorizationCodeInput {
    #[validate(length(min = 1, max = 255))]
    pub code: String,
    #[validate(length(min = 43, max = 128))]
    pub code_verifier: String,
    #[validate(length(min = 1, max = 2048))]
    pub redirect_uri: String,
    #[validate(length(min = 1, max = 2048))]
    pub client_id: String,
    #[serde(default)]
    #[validate(length(max = 2048))]
    pub resource: Option<String>,
}
