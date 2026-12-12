mod add_user_to_project_input;
mod default_add_user_to_project;

use crate::{
    business::{
        RelationshipBuilder, RequestContext,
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
                ProjectUser, ProjectUserBuilder,
                project_user_gateway::{ProjectUserGateway, ProjectUserGatewayError},
            },
            user::{
                User,
                user_gateway::{UserGateway, UserGatewayError},
            },
        },
        error::{
            GatewayError, ProjectArchivedError, ProjectNotFoundError, UnexpectedError,
            UserAlreadyPartOfProjectError, UserNotAllowedToAdministrateProjectError,
            UserNotFoundError, use_case_error,
        },
        usecases::outputs::project_user::ProjectUserDetailedOutput,
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use add_user_to_project_input::AddUserToProjectInput;

pub struct AddUserToProject {
    user_gateway: Arc<dyn UserGateway>,
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
}

use_case_error! {
    pub enum AddUserToProjectError {
        ProjectArchived(ProjectArchivedError),
        UserNotAllowedToAdministrateProject(UserNotAllowedToAdministrateProjectError),
        UserAlreadyPartOfProject(UserAlreadyPartOfProjectError),
        ProjectNotFound(ProjectNotFoundError),
        UserNotFound(UserNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<UserGatewayError> for AddUserToProjectError {
    fn from(error: UserGatewayError) -> Self {
        match error {
            UserGatewayError::Gateway(error) => error.into(),
            UserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<OrganizationUserGatewayError> for AddUserToProjectError {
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
impl From<ProjectGatewayError> for AddUserToProjectError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for AddUserToProjectError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(error) => error.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl AddUserToProject {
    async fn execute(
        &self,
        input: AddUserToProjectInput,
    ) -> Result<ProjectUserDetailedOutput, AddUserToProjectError> {
        let user = self.authenticated_user()?;
        let project = self.retrieve_project(input.project_id).await?;
        self.ensure_administrates_project(&project, &user).await?;
        project.ensure_is_not_archived()?;
        let user_to_add = self.retrieve_user(input.user_id).await?;
        let membership = self.add_user_to_project(&project, &user_to_add).await?;

        Ok((&membership).into())
    }

    fn authenticated_user(&self) -> Result<User, AddUserToProjectError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_project(&self, project_id: Uuid) -> Result<Project, AddUserToProjectError> {
        self.project_gateway
            .find_one_by_id(project_id)
            .await?
            .ok_or_else(|| ProjectNotFoundError.into())
    }

    async fn ensure_administrates_project(
        &self,
        project: &Project,
        user: &User,
    ) -> Result<(Option<ProjectUser>, Option<OrganizationUser>), AddUserToProjectError> {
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

    async fn retrieve_user(&self, user_id: Uuid) -> Result<User, AddUserToProjectError> {
        self.user_gateway
            .find_one_by_id(user_id)
            .await?
            .ok_or_else(|| UserNotFoundError.into())
    }

    async fn add_user_to_project(
        &self,
        project: &Project,
        user_to_add: &User,
    ) -> Result<ProjectUser, AddUserToProjectError> {
        let membership = ProjectUserBuilder::between(project, user_to_add).build();
        self.project_user_gateway.save(&membership).await?;

        Ok(membership)
    }
}
