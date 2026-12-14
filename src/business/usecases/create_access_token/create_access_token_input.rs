use crate::business::entities::{
    access_token::AccessTokenLifetime, assistant_scope::AssistantScope,
};
use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct CreateAccessTokenInput {
    #[transform(trim)]
    #[validate(length(min = 1, max = 100))]
    pub name: String,
    #[validate(length(min = 1, max = 2))]
    pub scopes: Vec<AssistantScope>,
    #[serde(default)]
    pub lifetime: AccessTokenLifetime,
}
