mod default_show_feature;
mod show_feature_input;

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
        project::{
            Project,
            project_gateway::{ProjectGateway, ProjectGatewayError},
        },
        project_user::project_user_gateway::{ProjectUserGateway, ProjectUserGatewayError},
        user::User,
    },
    error::{
        FeatureNotFoundError, GatewayError, UnexpectedError, UserNotAllowedToReadProjectError,
        use_case_error,
    },
    usecases::outputs::feature::FeatureDetailedOutput,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use show_feature_input::ShowFeatureInput;

pub struct ShowFeature {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    feature_gateway: Arc<dyn FeatureGateway>,
}

use_case_error! {
    pub enum ShowFeatureError {
        UserNotAllowedToReadProject(UserNotAllowedToReadProjectError),
        FeatureNotFound(FeatureNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for ShowFeatureError {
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
impl From<ProjectGatewayError> for ShowFeatureError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for ShowFeatureError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<FeatureGatewayError> for ShowFeatureError {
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
impl ShowFeature {
    async fn execute(
        &self,
        input: ShowFeatureInput,
    ) -> Result<FeatureDetailedOutput, ShowFeatureError> {
        let requester = self.requester()?;
        let feature = self.retrieve_feature(input.feature_id).await?;
        let project = self.project_of_feature(&feature).await?;
        self.ensure_can_be_read_by(&project, requester.as_ref())
            .await?;

        Ok((&feature).into())
    }

    fn requester(&self) -> Result<Option<User>, ShowFeatureError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone())
    }

    async fn retrieve_feature(&self, feature_id: Uuid) -> Result<Feature, ShowFeatureError> {
        self.feature_gateway
            .find_one_by_id(feature_id)
            .await?
            .ok_or_else(|| FeatureNotFoundError.into())
    }

    async fn project_of_feature(&self, feature: &Feature) -> Result<Project, ShowFeatureError> {
        Ok(self
            .project_gateway
            .find_one_by_feature(feature)
            .await?
            .ok_or(UnexpectedError)?)
    }

    async fn ensure_can_be_read_by(
        &self,
        project: &Project,
        requester: Option<&User>,
    ) -> Result<(), ShowFeatureError> {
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
}
