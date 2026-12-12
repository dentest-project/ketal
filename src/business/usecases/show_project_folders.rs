mod default_show_project_folders;
mod show_project_folders_input;

use crate::business::{
    RequestContext,
    entities::{
        organization_user::organization_user_gateway::{
            OrganizationUserGateway, OrganizationUserGatewayError,
        },
        path::{
            Path,
            path_gateway::{PathGateway, PathGatewayError},
            path_presenter::FolderTree,
        },
        project::{
            Project,
            project_gateway::{ProjectGateway, ProjectGatewayError},
        },
        project_user::project_user_gateway::{ProjectUserGateway, ProjectUserGatewayError},
        user::User,
    },
    error::{
        GatewayError, ProjectNotFoundError, UnexpectedError, UserNotAllowedToReadProjectError,
        use_case_error,
    },
    usecases::outputs::path::ProjectFolderTreeOutput,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use show_project_folders_input::ShowProjectFoldersInput;

pub struct ShowProjectFolders {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    path_gateway: Arc<dyn PathGateway>,
}

use_case_error! {
    pub enum ShowProjectFoldersError {
        UserNotAllowedToReadProject(UserNotAllowedToReadProjectError),
        ProjectNotFound(ProjectNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for ShowProjectFoldersError {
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
impl From<ProjectGatewayError> for ShowProjectFoldersError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for ShowProjectFoldersError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<PathGatewayError> for ShowProjectFoldersError {
    fn from(error: PathGatewayError) -> Self {
        match error {
            PathGatewayError::FolderAlreadyExists(_) => UnexpectedError.into(),
            PathGatewayError::Gateway(error) => error.into(),
            PathGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase]
impl ShowProjectFolders {
    async fn execute(
        &self,
        input: ShowProjectFoldersInput,
    ) -> Result<ProjectFolderTreeOutput, ShowProjectFoldersError> {
        let requester = self.requester()?;
        let project = self.retrieve_project(input.project_id).await?;
        self.ensure_can_be_read_by(&project, requester.as_ref())
            .await?;
        let folders = self.retrieve_folders(&project).await?;

        Ok(FolderTree {
            folders: &folders,
            project: &project,
        }
        .into())
    }

    fn requester(&self) -> Result<Option<User>, ShowProjectFoldersError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone())
    }

    async fn retrieve_project(&self, project_id: Uuid) -> Result<Project, ShowProjectFoldersError> {
        self.project_gateway
            .find_one_by_id(project_id)
            .await?
            .ok_or_else(|| ProjectNotFoundError.into())
    }

    async fn ensure_can_be_read_by(
        &self,
        project: &Project,
        requester: Option<&User>,
    ) -> Result<(), ShowProjectFoldersError> {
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

    async fn retrieve_folders(
        &self,
        project: &Project,
    ) -> Result<Vec<Path>, ShowProjectFoldersError> {
        Ok(self.path_gateway.find_all_of_project(project).await?)
    }
}
