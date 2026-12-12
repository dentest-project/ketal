mod default_delete_step;
mod delete_step_input;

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
            step::{
                Step,
                step_gateway::{StepGateway, StepGatewayError},
            },
            user::User,
        },
        error::{
            GatewayError, ProjectArchivedError, StepNotFoundError, UnexpectedError,
            UserNotAllowedToWriteInProjectError, use_case_error,
        },
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use delete_step_input::DeleteStepInput;

pub struct DeleteStep {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    step_gateway: Arc<dyn StepGateway>,
}

use_case_error! {
    pub enum DeleteStepError {
        ProjectArchived(ProjectArchivedError),
        UserNotAllowedToWriteInProject(UserNotAllowedToWriteInProjectError),
        StepNotFound(StepNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for DeleteStepError {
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
impl From<ProjectGatewayError> for DeleteStepError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for DeleteStepError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<StepGatewayError> for DeleteStepError {
    fn from(error: StepGatewayError) -> Self {
        match error {
            StepGatewayError::Gateway(error) => error.into(),
            StepGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl DeleteStep {
    async fn execute(&self, input: DeleteStepInput) -> Result<(), DeleteStepError> {
        let user = self.authenticated_user()?;
        let step = self.retrieve_step(input.step_id).await?;
        let project = self.project_of_step(&step).await?;
        self.ensure_can_write(&project, &user).await?;
        project.ensure_is_not_archived()?;
        self.step_gateway.delete(&step).await?;

        Ok(())
    }

    fn authenticated_user(&self) -> Result<User, DeleteStepError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_step(&self, step_id: Uuid) -> Result<Step, DeleteStepError> {
        self.step_gateway
            .find_one_by_id(step_id)
            .await?
            .ok_or_else(|| StepNotFoundError.into())
    }

    async fn project_of_step(&self, step: &Step) -> Result<Project, DeleteStepError> {
        Ok(self
            .project_gateway
            .find_one_by_step(step)
            .await?
            .ok_or(UnexpectedError)?)
    }

    async fn ensure_can_write(
        &self,
        project: &Project,
        user: &User,
    ) -> Result<(), DeleteStepError> {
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
