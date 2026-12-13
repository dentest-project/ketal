use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct RefreshAssistantTokensInput {
    #[validate(length(min = 1, max = 255))]
    pub refresh_token: String,
    #[validate(length(min = 1, max = 2048))]
    pub client_id: String,
    #[serde(default)]
    #[validate(length(max = 2048))]
    pub resource: Option<String>,
}
