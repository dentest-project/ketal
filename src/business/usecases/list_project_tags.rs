mod default_list_project_tags;
mod list_project_tags_input;

use crate::business::{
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
        tag::{
            Tag,
            tag_gateway::{TagGateway, TagGatewayError},
        },
        user::User,
    },
    error::{
        GatewayError, ProjectNotFoundError, UnexpectedError, UserNotAllowedToReadProjectError,
        use_case_error,
    },
    usecases::outputs::tag::TagListOutput,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use list_project_tags_input::ListProjectTagsInput;

pub struct ListProjectTags {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    tag_gateway: Arc<dyn TagGateway>,
}

use_case_error! {
    pub enum ListProjectTagsError {
        UserNotAllowedToReadProject(UserNotAllowedToReadProjectError),
        ProjectNotFound(ProjectNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for ListProjectTagsError {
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
impl From<ProjectGatewayError> for ListProjectTagsError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for ListProjectTagsError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<TagGatewayError> for ListProjectTagsError {
    fn from(error: TagGatewayError) -> Self {
        match error {
            TagGatewayError::Gateway(error) => error.into(),
            TagGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase]
impl ListProjectTags {
    async fn execute(
        &self,
        input: ListProjectTagsInput,
    ) -> Result<TagListOutput, ListProjectTagsError> {
        let requester = self.requester()?;
        let project = self.retrieve_project(input.project_id).await?;
        self.ensure_can_be_read_by(&project, requester.as_ref())
            .await?;
        let tags = self.retrieve_tags(&project).await?;

        Ok(tags.as_slice().into())
    }

    fn requester(&self) -> Result<Option<User>, ListProjectTagsError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone())
    }

    async fn retrieve_project(&self, project_id: Uuid) -> Result<Project, ListProjectTagsError> {
        self.project_gateway
            .find_one_by_id(project_id)
            .await?
            .ok_or_else(|| ProjectNotFoundError.into())
    }

    async fn ensure_can_be_read_by(
        &self,
        project: &Project,
        requester: Option<&User>,
    ) -> Result<(), ListProjectTagsError> {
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

    async fn retrieve_tags(&self, project: &Project) -> Result<Vec<Tag>, ListProjectTagsError> {
        Ok(self.tag_gateway.find_by_project(project).await?)
    }
}
