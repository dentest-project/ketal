mod default_leave_project;
mod leave_project_input;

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
            user::User,
        },
        error::{
            GatewayError, ProjectNeedsAnAdministratorError, ProjectNotFoundError, UnexpectedError,
            UserNotPartOfProjectError, use_case_error,
        },
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use leave_project_input::LeaveProjectInput;

pub struct LeaveProject {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
}

use_case_error! {
    pub enum LeaveProjectError {
        ProjectNeedsAnAdministrator(ProjectNeedsAnAdministratorError),
        UserNotPartOfProject(UserNotPartOfProjectError),
        ProjectNotFound(ProjectNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for LeaveProjectError {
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
impl From<ProjectGatewayError> for LeaveProjectError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for LeaveProjectError {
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
impl LeaveProject {
    async fn execute(&self, input: LeaveProjectInput) -> Result<(), LeaveProjectError> {
        let user = self.authenticated_user()?;
        let project = self.retrieve_project(input.project_id).await?;
        let membership = self.project_membership(&project, &user).await?;
        let members = self.retrieve_members(&project).await?;
        let organization_members = self.retrieve_organization_members(&project).await?;
        membership.ensure_can_be_removed_from(&members, &organization_members)?;
        self.remove_membership(&membership).await?;

        Ok(())
    }

    fn authenticated_user(&self) -> Result<User, LeaveProjectError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_project(&self, project_id: Uuid) -> Result<Project, LeaveProjectError> {
        self.project_gateway
            .find_one_by_id(project_id)
            .await?
            .ok_or_else(|| ProjectNotFoundError.into())
    }

    async fn project_membership(
        &self,
        project: &Project,
        user: &User,
    ) -> Result<ProjectUser, LeaveProjectError> {
        self.project_user_gateway
            .find_one_by_project_and_user(project, user)
            .await?
            .ok_or_else(|| UserNotPartOfProjectError.into())
    }

    async fn retrieve_members(
        &self,
        project: &Project,
    ) -> Result<Vec<ProjectUser>, LeaveProjectError> {
        Ok(self.project_user_gateway.find_by_project(project).await?)
    }
    async fn retrieve_organization_members(
        &self,
        project: &Project,
    ) -> Result<Vec<OrganizationUser>, LeaveProjectError> {
        Ok(self
            .organization_user_gateway
            .find_by_project(project)
            .await?)
    }
    async fn remove_membership(&self, membership: &ProjectUser) -> Result<(), LeaveProjectError> {
        Ok(self.project_user_gateway.delete(membership).await?)
    }
}
