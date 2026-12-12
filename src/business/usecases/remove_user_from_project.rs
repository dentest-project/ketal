mod default_remove_user_from_project;
mod remove_user_from_project_input;

use crate::{
    business::{
        RequestContext,
        entities::{
            organization_user::{
                OrganizationUser,
                organization_user_gateway::{
                    OrganizationUserGateway, OrganizationUserGatewayError,
                },
            },
            project::{
                Project,
                project_gateway::{ProjectGateway, ProjectGatewayError},
            },
            project_user::{
                ProjectUser,
                project_user_gateway::{ProjectUserGateway, ProjectUserGatewayError},
            },
            user::{
                User,
                user_gateway::{UserGateway, UserGatewayError},
            },
        },
        error::{
            GatewayError, ProjectArchivedError, ProjectNeedsAnAdministratorError,
            ProjectNotFoundError, UnexpectedError, UserNotAllowedToAdministrateProjectError,
            UserNotFoundError, UserNotPartOfProjectError, use_case_error,
        },
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use remove_user_from_project_input::RemoveUserFromProjectInput;

pub struct RemoveUserFromProject {
    user_gateway: Arc<dyn UserGateway>,
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
}

use_case_error! {
    pub enum RemoveUserFromProjectError {
        ProjectArchived(ProjectArchivedError),
        ProjectNeedsAnAdministrator(ProjectNeedsAnAdministratorError),
        UserNotAllowedToAdministrateProject(UserNotAllowedToAdministrateProjectError),
        UserNotPartOfProject(UserNotPartOfProjectError),
        ProjectNotFound(ProjectNotFoundError),
        UserNotFound(UserNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<UserGatewayError> for RemoveUserFromProjectError {
    fn from(error: UserGatewayError) -> Self {
        match error {
            UserGatewayError::Gateway(error) => error.into(),
            UserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<OrganizationUserGatewayError> for RemoveUserFromProjectError {
    fn from(error: OrganizationUserGatewayError) -> Self {
        match error {
            OrganizationUserGatewayError::UserAlreadyPartOfOrganization(_) => {
                UnexpectedError.into()
            }
            OrganizationUserGatewayError::Gateway(error) => error.into(),
            OrganizationUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectGatewayError> for RemoveUserFromProjectError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for RemoveUserFromProjectError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl RemoveUserFromProject {
    async fn execute(
        &self,
        input: RemoveUserFromProjectInput,
    ) -> Result<(), RemoveUserFromProjectError> {
        let user = self.authenticated_user()?;
        let project = self.retrieve_project(input.project_id).await?;
        self.ensure_administrates_project(&project, &user).await?;
        project.ensure_is_not_archived()?;
        let member = self.retrieve_user(input.user_id).await?;
        let membership = self.project_membership(&project, &member).await?;
        let members = self.retrieve_members(&project).await?;
        let organization_members = self.retrieve_organization_members(&project).await?;
        membership.ensure_can_be_removed_from(&members, &organization_members)?;
        self.remove_membership(&membership).await?;

        Ok(())
    }

    fn authenticated_user(&self) -> Result<User, RemoveUserFromProjectError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_project(
        &self,
        project_id: Uuid,
    ) -> Result<Project, RemoveUserFromProjectError> {
        self.project_gateway
            .find_one_by_id(project_id)
            .await?
            .ok_or_else(|| ProjectNotFoundError.into())
    }

    async fn ensure_administrates_project(
        &self,
        project: &Project,
        user: &User,
    ) -> Result<(Option<ProjectUser>, Option<OrganizationUser>), RemoveUserFromProjectError> {
        let project_membership = self
            .project_user_gateway
            .find_one_by_project_and_user(project, user)
            .await?;
        let organization_membership = self
            .organization_user_gateway
            .find_one_by_project_and_user(project, user)
            .await?;
        project.ensure_can_be_administrated_by(
            project_membership.as_ref(),
            organization_membership.as_ref(),
        )?;

        Ok((project_membership, organization_membership))
    }

    async fn retrieve_user(&self, user_id: Uuid) -> Result<User, RemoveUserFromProjectError> {
        self.user_gateway
            .find_one_by_id(user_id)
            .await?
            .ok_or_else(|| UserNotFoundError.into())
    }

    async fn project_membership(
        &self,
        project: &Project,
        user: &User,
    ) -> Result<ProjectUser, RemoveUserFromProjectError> {
        self.project_user_gateway
            .find_one_by_project_and_user(project, user)
            .await?
            .ok_or_else(|| UserNotPartOfProjectError.into())
    }

    async fn retrieve_members(
        &self,
        project: &Project,
    ) -> Result<Vec<ProjectUser>, RemoveUserFromProjectError> {
        Ok(self.project_user_gateway.find_by_project(project).await?)
    }
    async fn retrieve_organization_members(
        &self,
        project: &Project,
    ) -> Result<Vec<OrganizationUser>, RemoveUserFromProjectError> {
        Ok(self
            .organization_user_gateway
            .find_by_project(project)
            .await?)
    }
    async fn remove_membership(
        &self,
        membership: &ProjectUser,
    ) -> Result<(), RemoveUserFromProjectError> {
        Ok(self.project_user_gateway.delete(membership).await?)
    }
}
