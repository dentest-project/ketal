use crate::business::entities::project_user::ProjectPermission;
use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct ChangeProjectMemberPermissionsInput {
    pub project_id: Uuid,
    pub user_id: Uuid,
    pub permissions: Vec<ProjectPermission>,
}
