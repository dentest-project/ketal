mod default_show_project;
mod show_project_input;

use crate::business::{
    RequestContext,
    entities::{
        organization_user::{
            OrganizationUser,
            organization_user_gateway::{OrganizationUserGateway, OrganizationUserGatewayError},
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
        GatewayError, ProjectNotFoundError, UnexpectedError, UserNotAllowedToReadProjectError,
        use_case_error,
    },
    usecases::outputs::project::ProjectDetailedOutput,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;

pub use show_project_input::ShowProjectInput;

pub struct ShowProject {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
}

use_case_error! {
    pub enum ShowProjectError {
        UserNotAllowedToReadProject(UserNotAllowedToReadProjectError),
        ProjectNotFound(ProjectNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for ShowProjectError {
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
impl From<ProjectGatewayError> for ShowProjectError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for ShowProjectError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase]
impl ShowProject {
    async fn execute(
        &self,
        input: ShowProjectInput,
    ) -> Result<ProjectDetailedOutput, ShowProjectError> {
        let requester = self.requester()?;
        let project = self
            .retrieve_project_by_slugs(&input.project_slug, input.organization_slug.as_deref())
            .await?;
        self.ensure_can_be_read_by(&project, requester.as_ref())
            .await?;
        let membership = self
            .project_membership_of(&project, requester.as_ref())
            .await?;
        let organization_membership = self
            .organization_membership_of(&project, requester.as_ref())
            .await?;

        Ok(ProjectSeenBy {
            project: &project,
            membership: membership.as_ref(),
            organization_membership: organization_membership.as_ref(),
        }
        .into())
    }

    fn requester(&self) -> Result<Option<User>, ShowProjectError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone())
    }

    async fn ensure_can_be_read_by(
        &self,
        project: &Project,
        requester: Option<&User>,
    ) -> Result<(), ShowProjectError> {
        let (project_membership, organization_membership) = match requester {
            Some(user) => (
                self.project_user_gateway
                    .find_one_by_project_and_user(project, user)
                    .await?,
                self.organization_user_gateway
                    .find_one_by_project_and_user(project, user)
                    .await?,
            ),
            None => (None, None),
        };
        project.ensure_can_be_read_by(
            project_membership.as_ref(),
            organization_membership.as_ref(),
        )?;

        Ok(())
    }

    async fn retrieve_project_by_slugs(
        &self,
        project_slug: &str,
        organization_slug: Option<&str>,
    ) -> Result<Project, ShowProjectError> {
        self.project_gateway
            .find_one_by_slugs(project_slug, organization_slug)
            .await?
            .ok_or_else(|| ProjectNotFoundError.into())
    }

    async fn project_membership_of(
        &self,
        project: &Project,
        requester: Option<&User>,
    ) -> Result<Option<ProjectUser>, ShowProjectError> {
        match requester {
            Some(user) => Ok(self
                .project_user_gateway
                .find_one_by_project_and_user(project, user)
                .await?),
            None => Ok(None),
        }
    }

    async fn organization_membership_of(
        &self,
        project: &Project,
        requester: Option<&User>,
    ) -> Result<Option<OrganizationUser>, ShowProjectError> {
        match requester {
            Some(user) => Ok(self
                .organization_user_gateway
                .find_one_by_project_and_user(project, user)
                .await?),
            None => Ok(None),
        }
    }
}
