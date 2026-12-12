use super::{ProjectPermission, ProjectUser};
use crate::business::usecases::outputs::project_user::{
    ProjectMemberListOutput, ProjectMemberOutput, ProjectUserDetailedOutput, PullTokenOutput,
};

impl From<&ProjectUser> for ProjectUserDetailedOutput {
    fn from(project_user: &ProjectUser) -> Self {
        Self {
            project: (&project_user.project).into(),
            user: (&project_user.user).into(),
            permissions: project_user.permissions.clone(),
        }
    }
}

impl From<&ProjectUser> for ProjectMemberOutput {
    fn from(project_user: &ProjectUser) -> Self {
        Self {
            user: (&project_user.user).into(),
            permissions: project_user.effective_permissions(),
        }
    }
}

impl From<&[ProjectUser]> for ProjectMemberListOutput {
    fn from(project_users: &[ProjectUser]) -> Self {
        Self(
            project_users
                .iter()
                .map(ProjectMemberOutput::from)
                .collect(),
        )
    }
}

impl From<&ProjectUser> for PullTokenOutput {
    fn from(project_user: &ProjectUser) -> Self {
        Self {
            token: project_user.pull_token.clone(),
        }
    }
}

pub(crate) fn permissions_of(project_user: Option<&ProjectUser>) -> Vec<ProjectPermission> {
    project_user
        .map(ProjectUser::effective_permissions)
        .unwrap_or_default()
}
