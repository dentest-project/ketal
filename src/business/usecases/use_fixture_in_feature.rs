mod default_use_fixture_in_feature;
mod use_fixture_in_feature_input;

use crate::{
    business::{
        RequestContext,
        entities::{
            domain_fixture::{
                DomainFixture,
                domain_fixture_gateway::{DomainFixtureGateway, DomainFixtureGatewayError},
            },
            feature::{
                Feature, FeatureEvent,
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
            DomainFixtureNotFoundError, FeatureNotDraftError, FeatureNotFoundError,
            FixtureAlreadyUsedInFeatureError, GatewayError, ProjectArchivedError, UnexpectedError,
            UserNotAllowedToWriteInProjectError, use_case_error,
        },
        usecases::outputs::feature::FeatureDetailedOutput,
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use use_fixture_in_feature_input::UseFixtureInFeatureInput;

pub struct UseFixtureInFeature {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    feature_gateway: Arc<dyn FeatureGateway>,
    domain_fixture_gateway: Arc<dyn DomainFixtureGateway>,
}

use_case_error! {
    pub enum UseFixtureInFeatureError {
        ProjectArchived(ProjectArchivedError),
        UserNotAllowedToWriteInProject(UserNotAllowedToWriteInProjectError),
        FeatureNotDraft(FeatureNotDraftError),
        DomainFixtureNotFound(DomainFixtureNotFoundError),
        FixtureAlreadyUsedInFeature(FixtureAlreadyUsedInFeatureError),
        FeatureNotFound(FeatureNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for UseFixtureInFeatureError {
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
impl From<ProjectGatewayError> for UseFixtureInFeatureError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for UseFixtureInFeatureError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<DomainFixtureGatewayError> for UseFixtureInFeatureError {
    fn from(error: DomainFixtureGatewayError) -> Self {
        match error {
            DomainFixtureGatewayError::DomainFixtureAlreadyExists(_) => UnexpectedError.into(),
            DomainFixtureGatewayError::Gateway(error) => error.into(),
            DomainFixtureGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<FeatureGatewayError> for UseFixtureInFeatureError {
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
impl UseFixtureInFeature {
    async fn execute(
        &self,
        input: UseFixtureInFeatureInput,
    ) -> Result<FeatureDetailedOutput, UseFixtureInFeatureError> {
        let user = self.authenticated_user()?;
        let feature = self.retrieve_feature(input.feature_id).await?;
        let project = self.project_of_feature(&feature).await?;
        self.ensure_can_write(&project, &user).await?;
        project.ensure_is_not_archived()?;
        feature.ensure_is_draft()?;
        let fixtures = self
            .domain_fixture_gateway
            .find_by_project(&project)
            .await?;
        let fixture = DomainFixture::chosen_among(&fixtures, input.fixture_id)?;
        feature.use_fixture(&fixture, &user)?;
        let mut feature = feature;
        for linked in fixture.linked_among(&fixtures) {
            if let Some(event) = feature.use_linked_fixture(&linked, &user) {
                feature = self.record(&event, input.feature_id).await?;
            }
        }
        let event = feature.use_fixture(&fixture, &user)?;
        let feature = self.record(&event, input.feature_id).await?;

        Ok((&feature).into())
    }

    fn authenticated_user(&self) -> Result<User, UseFixtureInFeatureError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_feature(
        &self,
        feature_id: Uuid,
    ) -> Result<Feature, UseFixtureInFeatureError> {
        self.feature_gateway
            .find_one_by_id(feature_id)
            .await?
            .ok_or_else(|| FeatureNotFoundError.into())
    }

    async fn project_of_feature(
        &self,
        feature: &Feature,
    ) -> Result<Project, UseFixtureInFeatureError> {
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
    ) -> Result<(), UseFixtureInFeatureError> {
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

    async fn record(
        &self,
        event: &FeatureEvent,
        feature_id: Uuid,
    ) -> Result<Feature, UseFixtureInFeatureError> {
        self.feature_gateway.record(event).await?;
        let feature = self.retrieve_feature(feature_id).await?;

        Ok(feature)
    }
}
