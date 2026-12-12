mod create_folder_input;
mod default_create_folder;

use crate::{
    business::{
        EntityBuilder, RequestContext,
        entities::{
            organization_user::organization_user_gateway::{
                OrganizationUserGateway, OrganizationUserGatewayError,
            },
            path::{
                Path, PathBuilder,
                path_gateway::{PathGateway, PathGatewayError},
            },
            project::{
                Project,
                project_gateway::{ProjectGateway, ProjectGatewayError},
            },
            project_user::project_user_gateway::{ProjectUserGateway, ProjectUserGatewayError},
            user::User,
        },
        error::{
            FolderAlreadyExistsError, FolderNotFoundError, GatewayError, ProjectArchivedError,
            UnexpectedError, UserNotAllowedToWriteInProjectError, use_case_error,
        },
        usecases::outputs::path::PathListItemOutput,
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use create_folder_input::CreateFolderInput;

pub struct CreateFolder {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    path_gateway: Arc<dyn PathGateway>,
}

use_case_error! {
    pub enum CreateFolderError {
        ProjectArchived(ProjectArchivedError),
        UserNotAllowedToWriteInProject(UserNotAllowedToWriteInProjectError),
        FolderAlreadyExists(FolderAlreadyExistsError),
        FolderNotFound(FolderNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for CreateFolderError {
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
impl From<ProjectGatewayError> for CreateFolderError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for CreateFolderError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<PathGatewayError> for CreateFolderError {
    fn from(error: PathGatewayError) -> Self {
        match error {
            PathGatewayError::FolderAlreadyExists(error) => error.into(),
            PathGatewayError::Gateway(error) => error.into(),
            PathGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl CreateFolder {
    async fn execute(
        &self,
        input: CreateFolderInput,
    ) -> Result<PathListItemOutput, CreateFolderError> {
        let user = self.authenticated_user()?;
        let parent = self.retrieve_folder(input.parent_folder_id).await?;
        let project = self.project_of_folder(&parent).await?;
        self.ensure_can_write(&project, &user).await?;
        project.ensure_is_not_archived()?;
        let folder = self.create_folder(&parent, input.name).await?;

        Ok((&folder).into())
    }

    fn authenticated_user(&self) -> Result<User, CreateFolderError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_folder(&self, folder_id: Uuid) -> Result<Path, CreateFolderError> {
        self.path_gateway
            .find_one_by_id(folder_id)
            .await?
            .ok_or_else(|| FolderNotFoundError.into())
    }

    async fn project_of_folder(&self, folder: &Path) -> Result<Project, CreateFolderError> {
        Ok(self
            .project_gateway
            .find_one_by_folder(folder)
            .await?
            .ok_or(UnexpectedError)?)
    }

    async fn ensure_can_write(
        &self,
        project: &Project,
        user: &User,
    ) -> Result<(), CreateFolderError> {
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

    async fn create_folder(&self, parent: &Path, name: String) -> Result<Path, CreateFolderError> {
        let folder = PathBuilder::init().with_name(name).inside(parent).build();
        self.path_gateway.save(&folder).await?;

        Ok(folder)
    }
}
