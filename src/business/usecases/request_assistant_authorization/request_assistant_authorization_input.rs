use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct RequestAssistantAuthorizationInput {
    #[validate(length(min = 1, max = 2048))]
    pub client_id: String,
    #[validate(length(min = 1, max = 2048))]
    pub redirect_uri: String,
    pub response_type: String,
    #[serde(default)]
    #[validate(length(min = 43, max = 128))]
    pub code_challenge: Option<String>,
    #[serde(default)]
    pub code_challenge_method: Option<String>,
    #[serde(default)]
    #[validate(length(max = 255))]
    pub scope: Option<String>,
    #[serde(default)]
    #[validate(length(max = 1024))]
    pub state: Option<String>,
    #[serde(default)]
    #[validate(length(max = 2048))]
    pub resource: Option<String>,
}
