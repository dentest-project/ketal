pub mod project_builder;
pub mod project_gateway;
pub mod project_presenter;

#[cfg(test)]
mod project_test_stub;

pub use project_builder::ProjectBuilder;

use super::{
    organization::Organization, organization_user::OrganizationUser, path::Path,
    project_user::ProjectUser,
};
use crate::business::error::{
    IssueTrackerConfigurationNotFoundError, OrganizationArchivedError, ProjectArchivedError,
    ProjectNotArchivedError, UserNotAllowedToAdministrateProjectError,
    UserNotAllowedToReadProjectError, UserNotAllowedToWriteInProjectError,
};
use serde::{Deserialize, Serialize};
use std::time::SystemTime;
use uuid::Uuid;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectVisibility {
    Public,
    Internal,
    Private,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    pub(super) id: Uuid,
    title: String,
    slug: String,
    description: String,
    visibility: ProjectVisibility,
    pub(super) root_path: Option<Path>,
    pub(in crate::business::entities) organization: Option<Organization>,
    archived_at: Option<SystemTime>,
}

impl Project {
    pub(crate) fn rename(&mut self, title: String) {
        self.slug = slug_from_title(&title);
        self.title = title;
    }

    pub(crate) fn describe(&mut self, description: String) {
        self.description = description;
    }

    pub(crate) fn change_visibility(&mut self, visibility: ProjectVisibility) {
        self.visibility = visibility;
    }

    pub(crate) fn archive(&mut self) -> Result<(), ProjectArchivedError> {
        self.ensure_is_not_archived()?;
        self.archived_at = Some(SystemTime::now());

        Ok(())
    }

    pub(crate) fn ensure_needs_no_issue_tracker(
        &self,
    ) -> Result<(), IssueTrackerConfigurationNotFoundError> {
        match self.organization {
            Some(_) => Err(IssueTrackerConfigurationNotFoundError),
            None => Ok(()),
        }
    }

    pub(crate) fn ensure_organization_is_not_archived(
        &self,
    ) -> Result<(), OrganizationArchivedError> {
        match &self.organization {
            Some(organization) => organization.ensure_is_not_archived(),
            None => Ok(()),
        }
    }

    pub(crate) fn unarchive(&mut self) -> Result<(), ProjectNotArchivedError> {
        if self.archived_at.is_none() {
            return Err(ProjectNotArchivedError);
        }
        self.archived_at = None;

        Ok(())
    }

    pub(crate) fn archive_when_its_last_administrator_leaves(
        &mut self,
        leaving_membership: &ProjectUser,
        members: &[ProjectUser],
        organization_members: &[OrganizationUser],
    ) -> bool {
        if self.archived_at.is_some()
            || !leaving_membership
                .leaves_the_project_without_administrator(members, organization_members)
        {
            return false;
        }
        self.archived_at = Some(SystemTime::now());

        true
    }

    pub(crate) fn is_archived(&self) -> bool {
        self.archived_at.is_some()
            || self
                .organization
                .as_ref()
                .is_some_and(Organization::is_archived)
    }

    pub(crate) fn ensure_is_not_archived(&self) -> Result<(), ProjectArchivedError> {
        if self.is_archived() {
            Err(ProjectArchivedError)
        } else {
            Ok(())
        }
    }

    pub(crate) fn can_be_read_by(
        &self,
        project_membership: Option<&ProjectUser>,
        organization_membership: Option<&OrganizationUser>,
    ) -> bool {
        match self.visibility {
            ProjectVisibility::Public => true,
            ProjectVisibility::Internal => {
                project_membership.is_some() || organization_membership.is_some()
            }
            ProjectVisibility::Private => {
                project_membership.is_some()
                    || self.is_administrated_through(organization_membership)
            }
        }
    }

    pub(crate) fn is_administrated_through(
        &self,
        organization_membership: Option<&OrganizationUser>,
    ) -> bool {
        self.organization.is_some()
            && organization_membership.is_some_and(OrganizationUser::administrates)
    }

    pub(crate) fn ensure_can_be_administrated_by(
        &self,
        project_membership: Option<&ProjectUser>,
        organization_membership: Option<&OrganizationUser>,
    ) -> Result<(), UserNotAllowedToAdministrateProjectError> {
        if project_membership.is_some_and(ProjectUser::administrates)
            || self.is_administrated_through(organization_membership)
        {
            Ok(())
        } else {
            Err(UserNotAllowedToAdministrateProjectError)
        }
    }

    pub(crate) fn ensure_can_be_read_by(
        &self,
        project_membership: Option<&ProjectUser>,
        organization_membership: Option<&OrganizationUser>,
    ) -> Result<(), UserNotAllowedToReadProjectError> {
        if self.can_be_read_by(project_membership, organization_membership) {
            Ok(())
        } else {
            Err(UserNotAllowedToReadProjectError)
        }
    }

    pub(crate) fn ensure_can_be_written_by(
        &self,
        project_membership: Option<&ProjectUser>,
        organization_membership: Option<&OrganizationUser>,
    ) -> Result<(), UserNotAllowedToWriteInProjectError> {
        let allowed = match (project_membership, organization_membership) {
            _ if self.is_administrated_through(organization_membership) => true,
            (Some(project_membership), _) => project_membership.can_write(),
            (None, Some(organization_membership)) => {
                self.organization.is_some()
                    && self.visibility != ProjectVisibility::Private
                    && organization_membership.can_write_in_projects()
            }
            (None, None) => false,
        };

        if allowed {
            Ok(())
        } else {
            Err(UserNotAllowedToWriteInProjectError)
        }
    }
}

fn slug_from_title(title: &str) -> String {
    slug::slugify(title).chars().take(255).collect()
}
