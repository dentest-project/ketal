mod change_project_visibility_input;
mod default_change_project_visibility;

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
            GatewayError, ProjectArchivedError, ProjectNotFoundError, UnexpectedError,
            UserNotAllowedToAdministrateProjectError, use_case_error,
        },
        usecases::outputs::project::ProjectDetailedOutput,
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use change_project_visibility_input::ChangeProjectVisibilityInput;

pub struct ChangeProjectVisibility {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
}

use_case_error! {
    pub enum ChangeProjectVisibilityError {
        ProjectArchived(ProjectArchivedError),
        UserNotAllowedToAdministrateProject(UserNotAllowedToAdministrateProjectError),
        ProjectNotFound(ProjectNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for ChangeProjectVisibilityError {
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
impl From<ProjectGatewayError> for ChangeProjectVisibilityError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for ChangeProjectVisibilityError {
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
impl ChangeProjectVisibility {
    async fn execute(
        &self,
        input: ChangeProjectVisibilityInput,
    ) -> Result<ProjectDetailedOutput, ChangeProjectVisibilityError> {
        let user = self.authenticated_user()?;
        let mut project = self.retrieve_project(input.project_id).await?;
        let (membership, organization_membership) =
            self.ensure_administrates_project(&project, &user).await?;
        project.ensure_is_not_archived()?;
        project.change_visibility(input.visibility);
        self.save_project(&project).await?;

        Ok(ProjectSeenBy {
            project: &project,
            membership: membership.as_ref(),
            organization_membership: organization_membership.as_ref(),
        }
        .into())
    }

    fn authenticated_user(&self) -> Result<User, ChangeProjectVisibilityError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_project(
        &self,
        project_id: Uuid,
    ) -> Result<Project, ChangeProjectVisibilityError> {
        self.project_gateway
            .find_one_by_id(project_id)
            .await?
            .ok_or_else(|| ProjectNotFoundError.into())
    }

    async fn ensure_administrates_project(
        &self,
        project: &Project,
        user: &User,
    ) -> Result<(Option<ProjectUser>, Option<OrganizationUser>), ChangeProjectVisibilityError> {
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

    async fn save_project(&self, project: &Project) -> Result<(), ChangeProjectVisibilityError> {
        Ok(self.project_gateway.save(project).await?)
    }
}
