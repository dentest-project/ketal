mod default_rename_project;
mod rename_project_input;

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
                project_presenter::ProjectSeenBy,
            },
            project_user::{
                ProjectUser,
                project_user_gateway::{ProjectUserGateway, ProjectUserGatewayError},
            },
            user::User,
        },
        error::{
            GatewayError, ProjectAlreadyExistsError, ProjectArchivedError, ProjectNotFoundError,
            UnexpectedError, UserNotAllowedToAdministrateProjectError, use_case_error,
        },
        usecases::outputs::project::ProjectDetailedOutput,
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use rename_project_input::RenameProjectInput;

pub struct RenameProject {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
}

use_case_error! {
    pub enum RenameProjectError {
        ProjectArchived(ProjectArchivedError),
        UserNotAllowedToAdministrateProject(UserNotAllowedToAdministrateProjectError),
        ProjectAlreadyExists(ProjectAlreadyExistsError),
        ProjectNotFound(ProjectNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for RenameProjectError {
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
impl From<ProjectGatewayError> for RenameProjectError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(error) => error.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for RenameProjectError {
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
impl RenameProject {
    async fn execute(
        &self,
        input: RenameProjectInput,
    ) -> Result<ProjectDetailedOutput, RenameProjectError> {
        let user = self.authenticated_user()?;
        let mut project = self.retrieve_project(input.project_id).await?;
        let (membership, organization_membership) =
            self.ensure_administrates_project(&project, &user).await?;
        project.ensure_is_not_archived()?;
        project.rename(input.title);
        self.save_project(&project).await?;

        Ok(ProjectSeenBy {
            project: &project,
            membership: membership.as_ref(),
            organization_membership: organization_membership.as_ref(),
        }
        .into())
    }

    fn authenticated_user(&self) -> Result<User, RenameProjectError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_project(&self, project_id: Uuid) -> Result<Project, RenameProjectError> {
        self.project_gateway
            .find_one_by_id(project_id)
            .await?
            .ok_or_else(|| ProjectNotFoundError.into())
    }

    async fn ensure_administrates_project(
        &self,
        project: &Project,
        user: &User,
    ) -> Result<(Option<ProjectUser>, Option<OrganizationUser>), RenameProjectError> {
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

    async fn save_project(&self, project: &Project) -> Result<(), RenameProjectError> {
        Ok(self.project_gateway.save(project).await?)
    }
}
