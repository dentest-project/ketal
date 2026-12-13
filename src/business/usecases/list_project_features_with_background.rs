mod default_list_project_features_with_background;
mod list_project_features_with_background_input;

use crate::{
    business::{
        RequestContext,
        entities::{
            feature::{
                Feature,
                feature_gateway::{FeatureGateway, FeatureGatewayError},
            },
            organization_user::organization_user_gateway::{
                OrganizationUserGateway, OrganizationUserGatewayError,
            },
            project::{
                Project,
                project_gateway::{ProjectGateway, ProjectGatewayError},
            },
            project_user::project_user_gateway::{ProjectUserGateway, ProjectUserGatewayError},
            user::User,
        },
        error::{
            GatewayError, ProjectNotFoundError, UnexpectedError,
            UserNotAllowedToWriteInProjectError, use_case_error,
        },
        usecases::outputs::feature::FeatureSummaryOutput,
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use list_project_features_with_background_input::ListProjectFeaturesWithBackgroundInput;

pub struct ListProjectFeaturesWithBackground {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    feature_gateway: Arc<dyn FeatureGateway>,
}

use_case_error! {
    pub enum ListProjectFeaturesWithBackgroundError {
        UserNotAllowedToWriteInProject(UserNotAllowedToWriteInProjectError),
        ProjectNotFound(ProjectNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for ListProjectFeaturesWithBackgroundError {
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
impl From<ProjectGatewayError> for ListProjectFeaturesWithBackgroundError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for ListProjectFeaturesWithBackgroundError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<FeatureGatewayError> for ListProjectFeaturesWithBackgroundError {
    fn from(error: FeatureGatewayError) -> Self {
        match error {
            FeatureGatewayError::FeatureAlreadyExists(_) => UnexpectedError.into(),
            FeatureGatewayError::Gateway(error) => error.into(),
            FeatureGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl ListProjectFeaturesWithBackground {
    async fn execute(
        &self,
        input: ListProjectFeaturesWithBackgroundInput,
    ) -> Result<Vec<FeatureSummaryOutput>, ListProjectFeaturesWithBackgroundError> {
        let user = self.authenticated_user()?;
        let project = self.retrieve_project(input.project_id).await?;
        self.ensure_can_write(&project, &user).await?;
        let features = self.feature_gateway.find_by_project(&project).await?;

        Ok(Feature::with_background_among(&features)
            .iter()
            .map(FeatureSummaryOutput::from)
            .collect())
    }

    fn authenticated_user(&self) -> Result<User, ListProjectFeaturesWithBackgroundError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_project(
        &self,
        project_id: Uuid,
    ) -> Result<Project, ListProjectFeaturesWithBackgroundError> {
        self.project_gateway
            .find_one_by_id(project_id)
            .await?
            .ok_or_else(|| ProjectNotFoundError.into())
    }

    async fn ensure_can_write(
        &self,
        project: &Project,
        user: &User,
    ) -> Result<(), ListProjectFeaturesWithBackgroundError> {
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
