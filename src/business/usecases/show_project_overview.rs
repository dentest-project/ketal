mod default_show_project_overview;
mod show_project_overview_input;

use crate::business::{
    RequestContext,
    entities::{
        domain_entity::domain_entity_gateway::{DomainEntityGateway, DomainEntityGatewayError},
        domain_fixture::domain_fixture_gateway::{DomainFixtureGateway, DomainFixtureGatewayError},
        feature::feature_gateway::{FeatureGateway, FeatureGatewayError},
        organization_user::organization_user_gateway::{
            OrganizationUserGateway, OrganizationUserGatewayError,
        },
        project::{
            Project,
            project_gateway::{ProjectGateway, ProjectGatewayError},
        },
        project_user::project_user_gateway::{ProjectUserGateway, ProjectUserGatewayError},
        step::step_gateway::{StepGateway, StepGatewayError},
        user::User,
    },
    error::{
        GatewayError, ProjectNotFoundError, UnexpectedError, UserNotAllowedToReadProjectError,
        use_case_error,
    },
    usecases::outputs::{
        domain_entity::DomainEntityListOutput, domain_fixture::DomainFixtureListOutput,
        feature::FeatureOverviewOutput, project::ProjectOverviewOutput,
    },
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use show_project_overview_input::ShowProjectOverviewInput;

pub struct ShowProjectOverview {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    domain_entity_gateway: Arc<dyn DomainEntityGateway>,
    domain_fixture_gateway: Arc<dyn DomainFixtureGateway>,
    feature_gateway: Arc<dyn FeatureGateway>,
    step_gateway: Arc<dyn StepGateway>,
}

use_case_error! {
    pub enum ShowProjectOverviewError {
        UserNotAllowedToReadProject(UserNotAllowedToReadProjectError),
        ProjectNotFound(ProjectNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for ShowProjectOverviewError {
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
impl From<ProjectGatewayError> for ShowProjectOverviewError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for ShowProjectOverviewError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<DomainEntityGatewayError> for ShowProjectOverviewError {
    fn from(error: DomainEntityGatewayError) -> Self {
        match error {
            DomainEntityGatewayError::DomainEntityAlreadyExists(_) => UnexpectedError.into(),
            DomainEntityGatewayError::Gateway(error) => error.into(),
            DomainEntityGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<DomainFixtureGatewayError> for ShowProjectOverviewError {
    fn from(error: DomainFixtureGatewayError) -> Self {
        match error {
            DomainFixtureGatewayError::DomainFixtureAlreadyExists(_) => UnexpectedError.into(),
            DomainFixtureGatewayError::Gateway(error) => error.into(),
            DomainFixtureGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<FeatureGatewayError> for ShowProjectOverviewError {
    fn from(error: FeatureGatewayError) -> Self {
        match error {
            FeatureGatewayError::FeatureAlreadyExists(_) => UnexpectedError.into(),
            FeatureGatewayError::Gateway(error) => error.into(),
            FeatureGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<StepGatewayError> for ShowProjectOverviewError {
    fn from(error: StepGatewayError) -> Self {
        match error {
            StepGatewayError::Gateway(error) => error.into(),
            StepGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase]
impl ShowProjectOverview {
    async fn execute(
        &self,
        input: ShowProjectOverviewInput,
    ) -> Result<ProjectOverviewOutput, ShowProjectOverviewError> {
        let requester = self.requester()?;
        let project = self.retrieve_project(input.project_id).await?;
        self.ensure_can_be_read_by(&project, requester.as_ref())
            .await?;
        let domain_model = self.retrieve_domain_model(&project).await?;
        let fixtures = self.retrieve_fixtures(&project).await?;
        let features = self.retrieve_features(&project).await?;
        let steps = self.count_steps(&project).await?;

        Ok(ProjectOverviewOutput::of(
            &domain_model,
            &fixtures,
            features,
            steps,
        ))
    }

    fn requester(&self) -> Result<Option<User>, ShowProjectOverviewError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone())
    }

    async fn retrieve_project(
        &self,
        project_id: Uuid,
    ) -> Result<Project, ShowProjectOverviewError> {
        self.project_gateway
            .find_one_by_id(project_id)
            .await?
            .ok_or_else(|| ProjectNotFoundError.into())
    }

    async fn ensure_can_be_read_by(
        &self,
        project: &Project,
        requester: Option<&User>,
    ) -> Result<(), ShowProjectOverviewError> {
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

    async fn retrieve_domain_model(
        &self,
        project: &Project,
    ) -> Result<DomainEntityListOutput, ShowProjectOverviewError> {
        let entities = self.domain_entity_gateway.find_by_project(project).await?;

        Ok(entities.as_slice().into())
    }

    async fn retrieve_fixtures(
        &self,
        project: &Project,
    ) -> Result<DomainFixtureListOutput, ShowProjectOverviewError> {
        let entities = self.domain_entity_gateway.find_by_project(project).await?;
        let fixtures = self.domain_fixture_gateway.find_by_project(project).await?;

        Ok(DomainFixtureListOutput::of(&entities, &fixtures))
    }

    async fn retrieve_features(
        &self,
        project: &Project,
    ) -> Result<Vec<FeatureOverviewOutput>, ShowProjectOverviewError> {
        let features = self.feature_gateway.find_by_project(project).await?;

        Ok(features.iter().map(FeatureOverviewOutput::from).collect())
    }

    async fn count_steps(&self, project: &Project) -> Result<usize, ShowProjectOverviewError> {
        Ok(self.step_gateway.find_by_project(project).await?.len())
    }
}
