mod default_show_fixture;
mod show_fixture_input;

use crate::business::{
    RequestContext,
    entities::{
        domain_entity::domain_entity_gateway::{DomainEntityGateway, DomainEntityGatewayError},
        domain_fixture::{
            DomainFixture,
            domain_fixture_gateway::{DomainFixtureGateway, DomainFixtureGatewayError},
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
        DomainFixtureNotFoundError, GatewayError, UnexpectedError,
        UserNotAllowedToReadProjectError, use_case_error,
    },
    usecases::outputs::domain_fixture::DomainFixtureOutput,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use show_fixture_input::ShowFixtureInput;

pub struct ShowFixture {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    domain_entity_gateway: Arc<dyn DomainEntityGateway>,
    domain_fixture_gateway: Arc<dyn DomainFixtureGateway>,
}

use_case_error! {
    pub enum ShowFixtureError {
        UserNotAllowedToReadProject(UserNotAllowedToReadProjectError),
        DomainFixtureNotFound(DomainFixtureNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for ShowFixtureError {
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
impl From<ProjectGatewayError> for ShowFixtureError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for ShowFixtureError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<DomainEntityGatewayError> for ShowFixtureError {
    fn from(error: DomainEntityGatewayError) -> Self {
        match error {
            DomainEntityGatewayError::DomainEntityAlreadyExists(_) => UnexpectedError.into(),
            DomainEntityGatewayError::Gateway(error) => error.into(),
            DomainEntityGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<DomainFixtureGatewayError> for ShowFixtureError {
    fn from(error: DomainFixtureGatewayError) -> Self {
        match error {
            DomainFixtureGatewayError::DomainFixtureAlreadyExists(_) => UnexpectedError.into(),
            DomainFixtureGatewayError::Gateway(error) => error.into(),
            DomainFixtureGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase]
impl ShowFixture {
    async fn execute(
        &self,
        input: ShowFixtureInput,
    ) -> Result<DomainFixtureOutput, ShowFixtureError> {
        let requester = self.requester()?;
        let fixture = self.retrieve_fixture(input.fixture_id).await?;
        let project = self.project_of_fixture(&fixture).await?;
        self.ensure_can_be_read_by(&project, requester.as_ref())
            .await?;
        let entities = self.domain_entity_gateway.find_by_project(&project).await?;
        let fixtures = self
            .domain_fixture_gateway
            .find_by_project(&project)
            .await?;

        Ok(DomainFixtureOutput::of(&fixture, &entities, &fixtures))
    }

    fn requester(&self) -> Result<Option<User>, ShowFixtureError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone())
    }

    async fn retrieve_fixture(&self, fixture_id: Uuid) -> Result<DomainFixture, ShowFixtureError> {
        self.domain_fixture_gateway
            .find_one_by_id(fixture_id)
            .await?
            .ok_or_else(|| DomainFixtureNotFoundError.into())
    }

    async fn project_of_fixture(
        &self,
        fixture: &DomainFixture,
    ) -> Result<Project, ShowFixtureError> {
        Ok(self
            .project_gateway
            .find_one_by_fixture(fixture)
            .await?
            .ok_or(UnexpectedError)?)
    }

    async fn ensure_can_be_read_by(
        &self,
        project: &Project,
        requester: Option<&User>,
    ) -> Result<(), ShowFixtureError> {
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
