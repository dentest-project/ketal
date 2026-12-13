use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct PullFeaturesInput {
    pub pull_token: String,
    pub inline_parameter_wrapper: Option<String>,
}
