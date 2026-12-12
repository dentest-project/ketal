mod default_move_folder;
mod move_folder_input;

use crate::{
    business::{
        RequestContext,
        entities::{
            organization_user::organization_user_gateway::{
                OrganizationUserGateway, OrganizationUserGatewayError,
            },
            path::{
                Path,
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
            FolderAlreadyExistsError, FolderCannotBeMovedIntoItselfError,
            FolderCannotBeMovedToAnotherProjectError, FolderNotFoundError, GatewayError,
            ProjectArchivedError, RootFolderCannotBeChangedError, UnexpectedError,
            UserNotAllowedToWriteInProjectError, use_case_error,
        },
        usecases::outputs::path::PathListItemOutput,
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use move_folder_input::MoveFolderInput;

pub struct MoveFolder {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    path_gateway: Arc<dyn PathGateway>,
}

use_case_error! {
    pub enum MoveFolderError {
        ProjectArchived(ProjectArchivedError),
        UserNotAllowedToWriteInProject(UserNotAllowedToWriteInProjectError),
        RootFolderCannotBeChanged(RootFolderCannotBeChangedError),
        FolderCannotBeMovedIntoItself(FolderCannotBeMovedIntoItselfError),
        FolderCannotBeMovedToAnotherProject(FolderCannotBeMovedToAnotherProjectError),
        FolderAlreadyExists(FolderAlreadyExistsError),
        FolderNotFound(FolderNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for MoveFolderError {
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
impl From<ProjectGatewayError> for MoveFolderError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for MoveFolderError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<PathGatewayError> for MoveFolderError {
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
impl MoveFolder {
    async fn execute(&self, input: MoveFolderInput) -> Result<PathListItemOutput, MoveFolderError> {
        let user = self.authenticated_user()?;
        let mut folder = self.retrieve_folder(input.folder_id).await?;
        let project = self.project_of_folder(&folder).await?;
        self.ensure_can_write(&project, &user).await?;
        project.ensure_is_not_archived()?;
        folder.ensure_is_not_root()?;
        let new_parent = self.retrieve_folder(input.parent_folder_id).await?;
        folder.ensure_belongs_to_same_project_as(&new_parent)?;
        folder.ensure_does_not_contain(&new_parent)?;
        folder.move_into(&new_parent);
        self.save_folder(&folder).await?;

        Ok((&folder).into())
    }

    fn authenticated_user(&self) -> Result<User, MoveFolderError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_folder(&self, folder_id: Uuid) -> Result<Path, MoveFolderError> {
        self.path_gateway
            .find_one_by_id(folder_id)
            .await?
            .ok_or_else(|| FolderNotFoundError.into())
    }

    async fn project_of_folder(&self, folder: &Path) -> Result<Project, MoveFolderError> {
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
    ) -> Result<(), MoveFolderError> {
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

    async fn save_folder(&self, folder: &Path) -> Result<(), MoveFolderError> {
        Ok(self.path_gateway.save(folder).await?)
    }
}
