mod create_feature_input;
mod default_create_feature;

use crate::{
    business::{
        OwnedEntityBuilder, RequestContext,
        entities::{
            feature::{
                Feature, FeatureBuilder,
                feature_gateway::{FeatureGateway, FeatureGatewayError},
            },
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
            FeatureAlreadyExistsError, FolderNotFoundError, GatewayError, ProjectArchivedError,
            UnexpectedError, UserNotAllowedToWriteInProjectError, use_case_error,
        },
        usecases::outputs::feature::FeatureDetailedOutput,
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use create_feature_input::CreateFeatureInput;

pub struct CreateFeature {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    path_gateway: Arc<dyn PathGateway>,
    feature_gateway: Arc<dyn FeatureGateway>,
}

use_case_error! {
    pub enum CreateFeatureError {
        ProjectArchived(ProjectArchivedError),
        UserNotAllowedToWriteInProject(UserNotAllowedToWriteInProjectError),
        FeatureAlreadyExists(FeatureAlreadyExistsError),
        FolderNotFound(FolderNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for CreateFeatureError {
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
impl From<ProjectGatewayError> for CreateFeatureError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for CreateFeatureError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<PathGatewayError> for CreateFeatureError {
    fn from(error: PathGatewayError) -> Self {
        match error {
            PathGatewayError::FolderAlreadyExists(_) => UnexpectedError.into(),
            PathGatewayError::Gateway(error) => error.into(),
            PathGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<FeatureGatewayError> for CreateFeatureError {
    fn from(error: FeatureGatewayError) -> Self {
        match error {
            FeatureGatewayError::FeatureAlreadyExists(error) => error.into(),
            FeatureGatewayError::Gateway(error) => error.into(),
            FeatureGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl CreateFeature {
    async fn execute(
        &self,
        input: CreateFeatureInput,
    ) -> Result<FeatureDetailedOutput, CreateFeatureError> {
        let user = self.authenticated_user()?;
        let folder = self.retrieve_folder(input.folder_id).await?;
        let project = self.project_of_folder(&folder).await?;
        self.ensure_can_write(&project, &user).await?;
        project.ensure_is_not_archived()?;
        let feature = self.create_feature(&folder, input.title, &user).await?;

        Ok((&feature).into())
    }

    fn authenticated_user(&self) -> Result<User, CreateFeatureError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_folder(&self, folder_id: Uuid) -> Result<Path, CreateFeatureError> {
        self.path_gateway
            .find_one_by_id(folder_id)
            .await?
            .ok_or_else(|| FolderNotFoundError.into())
    }

    async fn project_of_folder(&self, folder: &Path) -> Result<Project, CreateFeatureError> {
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
    ) -> Result<(), CreateFeatureError> {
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

    async fn create_feature(
        &self,
        folder: &Path,
        title: String,
        author: &User,
    ) -> Result<Feature, CreateFeatureError> {
        let feature = FeatureBuilder::within(folder).with_title(title).build();
        let neighbours = self.feature_gateway.find_by_folder(folder).await?;
        feature.ensure_is_unique_among(&neighbours)?;
        self.feature_gateway
            .record(&feature.creation_by(author))
            .await?;

        Ok(feature)
    }
}
