mod default_regenerate_my_pull_token;
mod regenerate_my_pull_token_input;

use crate::{
    business::{
        RequestContext,
        entities::{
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
            GatewayError, ProjectNotFoundError, UnexpectedError, UserNotAllowedToPullProjectError,
            use_case_error,
        },
        services::PullTokenGenerator,
        usecases::outputs::project_user::PullTokenOutput,
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use regenerate_my_pull_token_input::RegenerateMyPullTokenInput;

pub struct RegenerateMyPullToken {
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    pull_token_generator: Arc<dyn PullTokenGenerator>,
}

use_case_error! {
    pub enum RegenerateMyPullTokenError {
        UserNotAllowedToPullProject(UserNotAllowedToPullProjectError),
        ProjectNotFound(ProjectNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<ProjectGatewayError> for RegenerateMyPullTokenError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for RegenerateMyPullTokenError {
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
impl RegenerateMyPullToken {
    async fn execute(
        &self,
        input: RegenerateMyPullTokenInput,
    ) -> Result<PullTokenOutput, RegenerateMyPullTokenError> {
        let user = self.authenticated_user()?;
        let project = self.retrieve_project(input.project_id).await?;
        let mut membership = self.pulling_membership(&project, &user).await?;
        membership.regenerate_pull_token(self.pull_token_generator.as_ref());
        self.save_membership(&membership).await?;

        Ok((&membership).into())
    }

    fn authenticated_user(&self) -> Result<User, RegenerateMyPullTokenError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_project(
        &self,
        project_id: Uuid,
    ) -> Result<Project, RegenerateMyPullTokenError> {
        self.project_gateway
            .find_one_by_id(project_id)
            .await?
            .ok_or_else(|| ProjectNotFoundError.into())
    }

    async fn pulling_membership(
        &self,
        project: &Project,
        user: &User,
    ) -> Result<ProjectUser, RegenerateMyPullTokenError> {
        let membership = self
            .project_user_gateway
            .find_one_by_project_and_user(project, user)
            .await?
            .ok_or(UserNotAllowedToPullProjectError)?;
        membership.ensure_can_pull()?;

        Ok(membership)
    }

    async fn save_membership(
        &self,
        membership: &ProjectUser,
    ) -> Result<(), RegenerateMyPullTokenError> {
        Ok(self.project_user_gateway.update(membership).await?)
    }
}
