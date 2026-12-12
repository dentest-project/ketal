pub mod organization_user_builder;
pub mod organization_user_gateway;
pub mod organization_user_presenter;

pub use organization_user_builder::OrganizationUserBuilder;

use super::{organization::Organization, user::User};
use crate::business::error::{
    OrganizationNeedsAnAdministratorError, UserNotAllowedToAdministrateOrganizationError,
    UserNotAllowedToCreateProjectInOrganizationError,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OrganizationPermission {
    Admin,
    ProjectCreate,
    ProjectWrite,
    Read,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrganizationUser {
    organization: Organization,
    user: User,
    permissions: Vec<OrganizationPermission>,
}

impl OrganizationUser {
    pub(crate) fn make_admin(&mut self) {
        if !self.permissions.contains(&OrganizationPermission::Admin) {
            self.permissions.push(OrganizationPermission::Admin);
        }
    }

    pub(crate) fn change_permissions(
        &mut self,
        permissions: Vec<OrganizationPermission>,
        members: &[Self],
    ) -> Result<(), OrganizationNeedsAnAdministratorError> {
        if self.administrates()
            && !permissions.contains(&OrganizationPermission::Admin)
            && self.is_the_only_administrator_among(members)
        {
            return Err(OrganizationNeedsAnAdministratorError);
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
    ) -> Result<(), OrganizationNeedsAnAdministratorError> {
        if self.is_the_last_administrator_among(members) {
            Err(OrganizationNeedsAnAdministratorError)
        } else {
            Ok(())
        }
    }

    pub(crate) fn is_the_last_administrator_among(&self, members: &[Self]) -> bool {
        self.administrates() && self.is_the_only_administrator_among(members)
    }

    fn is_the_only_administrator_among(&self, members: &[Self]) -> bool {
        !members
            .iter()
            .any(|member| member.user.id != self.user.id && member.administrates())
    }

    fn has_permission(&self, permission: OrganizationPermission) -> bool {
        self.permissions.contains(&permission)
    }

    pub(crate) fn is_an_administrator_other_than(&self, user: &User) -> bool {
        self.user.id != user.id && self.administrates()
    }

    pub(crate) fn administrates(&self) -> bool {
        self.has_permission(OrganizationPermission::Admin)
    }

    pub(crate) fn ensure_can_administrate(
        &self,
    ) -> Result<(), UserNotAllowedToAdministrateOrganizationError> {
        if self.administrates() {
            Ok(())
        } else {
            Err(UserNotAllowedToAdministrateOrganizationError)
        }
    }

    pub(crate) fn ensure_can_create_projects(
        &self,
    ) -> Result<(), UserNotAllowedToCreateProjectInOrganizationError> {
        if self.has_permission(OrganizationPermission::Admin)
            || self.has_permission(OrganizationPermission::ProjectCreate)
        {
            Ok(())
        } else {
            Err(UserNotAllowedToCreateProjectInOrganizationError)
        }
    }

    pub(crate) fn can_write_in_projects(&self) -> bool {
        self.has_permission(OrganizationPermission::Admin)
            || self.has_permission(OrganizationPermission::ProjectCreate)
            || self.has_permission(OrganizationPermission::ProjectWrite)
    }

    fn effective_permissions(&self) -> Vec<OrganizationPermission> {
        if self.permissions.is_empty() {
            vec![OrganizationPermission::Read]
        } else {
            self.permissions.clone()
        }
    }
}
