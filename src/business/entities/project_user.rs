pub mod project_user_builder;
pub mod project_user_gateway;
pub mod project_user_presenter;

#[cfg(test)]
mod project_user_test_stub;

pub use project_user_builder::ProjectUserBuilder;

use super::{organization_user::OrganizationUser, project::Project, user::User};
use crate::business::{
    error::{ProjectNeedsAnAdministratorError, UserNotAllowedToPullProjectError},
    services::PullTokenGenerator,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectPermission {
    Admin,
    Write,
    Pull,
    Read,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectUser {
    pub(in crate::business::entities) project: Project,
    user: User,
    permissions: Vec<ProjectPermission>,
    pull_token: String,
}

impl ProjectUser {
    pub(crate) fn make_admin(&mut self) {
        if !self.permissions.contains(&ProjectPermission::Admin) {
            self.permissions.push(ProjectPermission::Admin);
        }
    }

    pub(crate) fn change_permissions(
        &mut self,
        permissions: Vec<ProjectPermission>,
        members: &[Self],
        organization_members: &[OrganizationUser],
    ) -> Result<(), ProjectNeedsAnAdministratorError> {
        if !permissions.contains(&ProjectPermission::Admin)
            && self.is_the_last_administrator_among(members, organization_members)
        {
            return Err(ProjectNeedsAnAdministratorError);
        }

        self.permissions = Vec::new();

        for permission in permissions {
            if !self.permissions.contains(&permission) {
                self.permissions.push(permission);
            }
        }

        Ok(())
    }

    pub(crate) fn ensure_can_be_removed_from(
        &self,
        members: &[Self],
        organization_members: &[OrganizationUser],
    ) -> Result<(), ProjectNeedsAnAdministratorError> {
        if self.is_the_last_administrator_among(members, organization_members) {
            Err(ProjectNeedsAnAdministratorError)
        } else {
            Ok(())
        }
    }

    fn is_the_last_administrator_among(
        &self,
        members: &[Self],
        organization_members: &[OrganizationUser],
    ) -> bool {
        self.administrates()
            && self.is_the_only_administrator_among(members)
            && !organization_members
                .iter()
                .any(|member| self.project.is_administrated_through(Some(member)))
    }

    pub(crate) fn leaves_the_project_without_administrator(
        &self,
        members: &[Self],
        organization_members: &[OrganizationUser],
    ) -> bool {
        self.administrates()
            && self.is_the_only_administrator_among(members)
            && !organization_members.iter().any(|member| {
                member.is_an_administrator_other_than(&self.user)
                    && self.project.is_administrated_through(Some(member))
            })
    }

    fn is_the_only_administrator_among(&self, members: &[Self]) -> bool {
        !members
            .iter()
            .any(|member| member.user.id != self.user.id && member.administrates())
    }

    fn has_permission(&self, permission: ProjectPermission) -> bool {
        self.permissions.contains(&permission)
    }

    pub(crate) fn administrates(&self) -> bool {
        self.has_permission(ProjectPermission::Admin)
    }

    pub(crate) fn can_write(&self) -> bool {
        self.has_permission(ProjectPermission::Admin)
            || self.has_permission(ProjectPermission::Write)
    }

    pub(crate) fn ensure_can_pull(&self) -> Result<(), UserNotAllowedToPullProjectError> {
        if self.has_permission(ProjectPermission::Pull) {
            Ok(())
        } else {
            Err(UserNotAllowedToPullProjectError)
        }
    }

    pub(crate) fn ensure_has_pull_token(&mut self, generator: &dyn PullTokenGenerator) {
        if self.pull_token.is_empty() {
            self.pull_token = generator.generate();
        }
    }

    pub(crate) fn regenerate_pull_token(&mut self, generator: &dyn PullTokenGenerator) {
        self.pull_token = generator.generate();
    }

    pub(crate) fn concerns(&self, project: &Project) -> bool {
        self.project.id == project.id
    }

    fn effective_permissions(&self) -> Vec<ProjectPermission> {
        if self.permissions.is_empty() {
            vec![ProjectPermission::Read]
        } else {
            self.permissions.clone()
        }
    }
}
