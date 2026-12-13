mod default_move_feature;
mod move_feature_input;

use crate::{
    business::{
        RequestContext,
        entities::{
            feature::{
                Feature, FeatureEvent,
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
            FeatureAlreadyExistsError, FeatureCannotBeMovedToAnotherProjectError,
            FeatureNotFoundError, FolderNotFoundError, GatewayError, ProjectArchivedError,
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

pub use move_feature_input::MoveFeatureInput;

pub struct MoveFeature {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    feature_gateway: Arc<dyn FeatureGateway>,
    path_gateway: Arc<dyn PathGateway>,
}

use_case_error! {
    pub enum MoveFeatureError {
        ProjectArchived(ProjectArchivedError),
        UserNotAllowedToWriteInProject(UserNotAllowedToWriteInProjectError),
        FolderNotFound(FolderNotFoundError),
        FeatureCannotBeMovedToAnotherProject(FeatureCannotBeMovedToAnotherProjectError),
        FeatureAlreadyExists(FeatureAlreadyExistsError),
        FeatureNotFound(FeatureNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for MoveFeatureError {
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
impl From<ProjectGatewayError> for MoveFeatureError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for MoveFeatureError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<PathGatewayError> for MoveFeatureError {
    fn from(error: PathGatewayError) -> Self {
        match error {
            PathGatewayError::FolderAlreadyExists(_) => UnexpectedError.into(),
            PathGatewayError::Gateway(error) => error.into(),
            PathGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<FeatureGatewayError> for MoveFeatureError {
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
impl MoveFeature {
    async fn execute(
        &self,
        input: MoveFeatureInput,
    ) -> Result<FeatureDetailedOutput, MoveFeatureError> {
        let user = self.authenticated_user()?;
        let feature = self.retrieve_feature(input.feature_id).await?;
        let project = self.project_of_feature(&feature).await?;
        self.ensure_can_write(&project, &user).await?;
        project.ensure_is_not_archived()?;
        let folder = self.retrieve_folder(input.folder_id).await?;
        let event = feature.move_to(&folder, &user)?;
        let neighbours = self.feature_gateway.find_by_folder(&folder).await?;
        feature.ensure_is_unique_among(&neighbours)?;
        let feature = self.record(&event, input.feature_id).await?;

        Ok((&feature).into())
    }

    fn authenticated_user(&self) -> Result<User, MoveFeatureError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_feature(&self, feature_id: Uuid) -> Result<Feature, MoveFeatureError> {
        self.feature_gateway
            .find_one_by_id(feature_id)
            .await?
            .ok_or_else(|| FeatureNotFoundError.into())
    }

    async fn project_of_feature(&self, feature: &Feature) -> Result<Project, MoveFeatureError> {
        Ok(self
            .project_gateway
            .find_one_by_feature(feature)
            .await?
            .ok_or(UnexpectedError)?)
    }

    async fn ensure_can_write(
        &self,
        project: &Project,
        user: &User,
    ) -> Result<(), MoveFeatureError> {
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

    async fn retrieve_folder(&self, folder_id: Uuid) -> Result<Path, MoveFeatureError> {
        self.path_gateway
            .find_one_by_id(folder_id)
            .await?
            .ok_or_else(|| FolderNotFoundError.into())
    }

    async fn record(
        &self,
        event: &FeatureEvent,
        feature_id: Uuid,
    ) -> Result<Feature, MoveFeatureError> {
        self.feature_gateway.record(event).await?;
        let feature = self.retrieve_feature(feature_id).await?;

        Ok(feature)
    }
}
