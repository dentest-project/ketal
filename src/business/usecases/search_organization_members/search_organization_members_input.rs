use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct SearchOrganizationMembersInput {
    pub organization_id: Uuid,
    #[transform(trim)]
    #[validate(length(max = 255))]
    pub search: String,
}
