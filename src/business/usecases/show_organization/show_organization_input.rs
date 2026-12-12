use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct ShowOrganizationInput {
    #[transform(trim)]
    #[validate(length(min = 1, max = 255))]
    pub organization_slug: String,
}
