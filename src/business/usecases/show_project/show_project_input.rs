use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct ShowProjectInput {
    #[transform(trim)]
    #[validate(length(min = 1, max = 255))]
    pub project_slug: String,
    #[serde(default)]
    pub organization_slug: Option<String>,
}
