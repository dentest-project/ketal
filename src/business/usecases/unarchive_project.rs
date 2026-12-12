mod default_unarchive_project;
mod unarchive_project_input;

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
            GatewayError, OrganizationArchivedError, ProjectNotArchivedError, ProjectNotFoundError,
            UnexpectedError, UserNotAllowedToAdministrateProjectError, use_case_error,
        },
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use unarchive_project_input::UnarchiveProjectInput;

pub struct UnarchiveProject {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
}

use_case_error! {
    pub enum UnarchiveProjectError {
        UserNotAllowedToAdministrateProject(UserNotAllowedToAdministrateProjectError),
        OrganizationArchived(OrganizationArchivedError),
        ProjectNotArchived(ProjectNotArchivedError),
        ProjectNotFound(ProjectNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for UnarchiveProjectError {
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
impl From<ProjectGatewayError> for UnarchiveProjectError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for UnarchiveProjectError {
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
impl UnarchiveProject {
    async fn execute(&self, input: UnarchiveProjectInput) -> Result<(), UnarchiveProjectError> {
        let user = self.authenticated_user()?;
        let mut project = self.retrieve_project(input.project_id).await?;
        self.ensure_administrates_project(&project, &user).await?;
        project.ensure_organization_is_not_archived()?;
        project.unarchive()?;
        self.save_project(&project).await?;

        Ok(())
    }

    fn authenticated_user(&self) -> Result<User, UnarchiveProjectError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_project(&self, project_id: Uuid) -> Result<Project, UnarchiveProjectError> {
        self.project_gateway
            .find_one_by_id(project_id)
            .await?
            .ok_or_else(|| ProjectNotFoundError.into())
    }

    async fn ensure_administrates_project(
        &self,
        project: &Project,
        user: &User,
    ) -> Result<(Option<ProjectUser>, Option<OrganizationUser>), UnarchiveProjectError> {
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

    async fn save_project(&self, project: &Project) -> Result<(), UnarchiveProjectError> {
        Ok(self.project_gateway.save(project).await?)
    }
}
