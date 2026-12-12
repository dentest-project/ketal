use crate::business::entities::organization_user::OrganizationPermission;
use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct ChangeOrganizationMemberPermissionsInput {
    pub organization_id: Uuid,
    pub user_id: Uuid,
    pub permissions: Vec<OrganizationPermission>,
}
