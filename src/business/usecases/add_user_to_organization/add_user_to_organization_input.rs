use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct AddUserToOrganizationInput {
    pub organization_id: Uuid,
    pub user_id: Uuid,
}
