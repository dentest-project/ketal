use crate::business::{
    entities::project_user::ProjectPermission,
    usecases::outputs::{project::ProjectSummaryOutput, user::UserListItemOutput},
};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ProjectUserDetailedOutput {
    pub project: ProjectSummaryOutput,
    pub user: UserListItemOutput,
    pub permissions: Vec<ProjectPermission>,
}
