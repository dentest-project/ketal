mod default_show_folder;
mod show_folder_input;

use crate::business::{
    RequestContext,
    entities::{
        feature::{
            Feature,
            feature_gateway::{FeatureGateway, FeatureGatewayError},
        },
        organization_user::organization_user_gateway::{
            OrganizationUserGateway, OrganizationUserGatewayError,
        },
        path::{
            Path,
            path_gateway::{PathGateway, PathGatewayError},
            path_presenter::FolderContents,
        },
        project::{
            Project,
            project_gateway::{ProjectGateway, ProjectGatewayError},
        },
        project_user::project_user_gateway::{ProjectUserGateway, ProjectUserGatewayError},
        user::User,
    },
    error::{
        FolderNotFoundError, GatewayError, UnexpectedError, UserNotAllowedToReadProjectError,
        use_case_error,
    },
    usecases::outputs::path::FolderDetailedOutput,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use show_folder_input::ShowFolderInput;

pub struct ShowFolder {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    path_gateway: Arc<dyn PathGateway>,
    feature_gateway: Arc<dyn FeatureGateway>,
}

use_case_error! {
    pub enum ShowFolderError {
        UserNotAllowedToReadProject(UserNotAllowedToReadProjectError),
        FolderNotFound(FolderNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for ShowFolderError {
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
impl From<ProjectGatewayError> for ShowFolderError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for ShowFolderError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<PathGatewayError> for ShowFolderError {
    fn from(error: PathGatewayError) -> Self {
        match error {
            PathGatewayError::FolderAlreadyExists(_) => UnexpectedError.into(),
            PathGatewayError::Gateway(error) => error.into(),
            PathGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<FeatureGatewayError> for ShowFolderError {
    fn from(error: FeatureGatewayError) -> Self {
        match error {
            FeatureGatewayError::FeatureAlreadyExists(_) => UnexpectedError.into(),
            FeatureGatewayError::Gateway(error) => error.into(),
            FeatureGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase]
impl ShowFolder {
    async fn execute(
        &self,
        input: ShowFolderInput,
    ) -> Result<FolderDetailedOutput, ShowFolderError> {
        let requester = self.requester()?;
        let folder = self.retrieve_folder(input.folder_id).await?;
        let project = self.project_of_folder(&folder).await?;
        self.ensure_can_be_read_by(&project, requester.as_ref())
            .await?;
        let sub_folders = self.retrieve_sub_folders(&folder).await?;
        let features = self.retrieve_features(&folder).await?;

        Ok(FolderContents {
            folder: &folder,
            project: &project,
            sub_folders: &sub_folders,
            features: &features,
        }
        .into())
    }

    fn requester(&self) -> Result<Option<User>, ShowFolderError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone())
    }

    async fn retrieve_folder(&self, folder_id: Uuid) -> Result<Path, ShowFolderError> {
        self.path_gateway
            .find_one_by_id(folder_id)
            .await?
            .ok_or_else(|| FolderNotFoundError.into())
    }

    async fn project_of_folder(&self, folder: &Path) -> Result<Project, ShowFolderError> {
        Ok(self
            .project_gateway
            .find_one_by_folder(folder)
            .await?
            .ok_or(UnexpectedError)?)
    }

    async fn ensure_can_be_read_by(
        &self,
        project: &Project,
        requester: Option<&User>,
    ) -> Result<(), ShowFolderError> {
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

    async fn retrieve_sub_folders(&self, folder: &Path) -> Result<Vec<Path>, ShowFolderError> {
        Ok(self.path_gateway.find_sub_folders(folder).await?)
    }

    async fn retrieve_features(&self, folder: &Path) -> Result<Vec<Feature>, ShowFolderError> {
        Ok(self.feature_gateway.find_by_folder(folder).await?)
    }
}
