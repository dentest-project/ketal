use crate::business::{
    entities::project_user::ProjectPermission, usecases::outputs::user::UserListItemOutput,
};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ProjectMemberOutput {
    pub user: UserListItemOutput,
    pub permissions: Vec<ProjectPermission>,
}
