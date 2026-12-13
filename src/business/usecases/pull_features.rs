mod default_pull_features;
mod pull_features_input;

use crate::business::{
    entities::{
        feature::{
            Feature, FeatureWriting,
            feature_gateway::{FeatureGateway, FeatureGatewayError},
        },
        project_user::{
            ProjectUser,
            project_user_gateway::{ProjectUserGateway, ProjectUserGatewayError},
        },
    },
    error::{
        GatewayError, InvalidPullTokenError, UnexpectedError, UserNotAllowedToPullProjectError,
        use_case_error,
    },
    usecases::outputs::feature::PulledFeatureOutput,
};
use jsonrpc_usecase::UseCase;
use macros::Transactional;
use std::sync::Arc;

pub use pull_features_input::PullFeaturesInput;

pub struct PullFeatures {
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    feature_gateway: Arc<dyn FeatureGateway>,
}

use_case_error! {
    pub enum PullFeaturesError {
        InvalidPullToken(InvalidPullTokenError),
        UserNotAllowedToPullProject(UserNotAllowedToPullProjectError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<ProjectUserGatewayError> for PullFeaturesError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}

impl From<FeatureGatewayError> for PullFeaturesError {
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
impl PullFeatures {
    async fn execute(
        &self,
        input: PullFeaturesInput,
    ) -> Result<Vec<PulledFeatureOutput>, PullFeaturesError> {
        let member = self.member_holding(&input.pull_token).await?;
        member.ensure_can_pull()?;
        let features = self.feature_gateway.find_by_project_of(&member).await?;
        let writing = FeatureWriting::Gherkin {
            inline_parameter_wrapper: input.inline_parameter_wrapper.unwrap_or_default(),
        };

        Ok(Feature::pullable_among(&features)
            .iter()
            .map(|feature| PulledFeatureOutput::from((feature, &writing)))
            .collect())
    }

    async fn member_holding(&self, pull_token: &str) -> Result<ProjectUser, PullFeaturesError> {
        self.project_user_gateway
            .find_one_by_pull_token(pull_token)
            .await?
            .ok_or_else(|| InvalidPullTokenError.into())
    }
}
