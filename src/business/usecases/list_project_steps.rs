mod default_list_project_steps;
mod list_project_steps_input;

use crate::{
    business::{
        RequestContext,
        entities::{
            organization_user::organization_user_gateway::{
                OrganizationUserGateway, OrganizationUserGatewayError,
            },
            project::{
                Project,
                project_gateway::{ProjectGateway, ProjectGatewayError},
            },
            project_user::project_user_gateway::{ProjectUserGateway, ProjectUserGatewayError},
            step::step_gateway::{StepGateway, StepGatewayError},
            user::User,
        },
        error::{
            GatewayError, ProjectNotFoundError, UnexpectedError,
            UserNotAllowedToWriteInProjectError, use_case_error,
        },
        usecases::outputs::step::StepListOutput,
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use list_project_steps_input::ListProjectStepsInput;

pub struct ListProjectSteps {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    step_gateway: Arc<dyn StepGateway>,
}

use_case_error! {
    pub enum ListProjectStepsError {
        UserNotAllowedToWriteInProject(UserNotAllowedToWriteInProjectError),
        ProjectNotFound(ProjectNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for ListProjectStepsError {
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
impl From<ProjectGatewayError> for ListProjectStepsError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for ListProjectStepsError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<StepGatewayError> for ListProjectStepsError {
    fn from(error: StepGatewayError) -> Self {
        match error {
            StepGatewayError::Gateway(error) => error.into(),
            StepGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl ListProjectSteps {
    async fn execute(
        &self,
        input: ListProjectStepsInput,
    ) -> Result<StepListOutput, ListProjectStepsError> {
        let user = self.authenticated_user()?;
        let project = self.retrieve_project(input.project_id).await?;
        self.ensure_can_write(&project, &user).await?;
        let steps = self.step_gateway.find_by_project(&project).await?;

        Ok(steps.as_slice().into())
    }

    fn authenticated_user(&self) -> Result<User, ListProjectStepsError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_project(&self, project_id: Uuid) -> Result<Project, ListProjectStepsError> {
        self.project_gateway
            .find_one_by_id(project_id)
            .await?
            .ok_or_else(|| ProjectNotFoundError.into())
    }

    async fn ensure_can_write(
        &self,
        project: &Project,
        user: &User,
    ) -> Result<(), ListProjectStepsError> {
        let project_membership = self
            .project_user_gateway
            .find_one_by_project_and_user(project, user)
            .await?;
        let organization_membership = self
            .organization_user_gateway
            .find_one_by_project_and_user(project, user)
            .await?;
        project.ensure_can_be_written_by(
            project_membership.as_ref(),
            organization_membership.as_ref(),
        )?;

        Ok(())
    }
}
