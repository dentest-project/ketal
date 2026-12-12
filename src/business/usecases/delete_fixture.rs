mod default_delete_fixture;
mod delete_fixture_input;

use crate::{
    business::{
        RequestContext,
        entities::{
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
            DomainFixtureNotFoundError, DomainFixtureUsedByAnotherFixtureError, GatewayError,
            ProjectArchivedError, UnexpectedError, UserNotAllowedToWriteInProjectError,
            use_case_error,
        },
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use delete_fixture_input::DeleteFixtureInput;

pub struct DeleteFixture {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    domain_fixture_gateway: Arc<dyn DomainFixtureGateway>,
}

use_case_error! {
    pub enum DeleteFixtureError {
        ProjectArchived(ProjectArchivedError),
        UserNotAllowedToWriteInProject(UserNotAllowedToWriteInProjectError),
        DomainFixtureUsedByAnotherFixture(DomainFixtureUsedByAnotherFixtureError),
        DomainFixtureNotFound(DomainFixtureNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for DeleteFixtureError {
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
impl From<ProjectGatewayError> for DeleteFixtureError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for DeleteFixtureError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<DomainFixtureGatewayError> for DeleteFixtureError {
    fn from(error: DomainFixtureGatewayError) -> Self {
        match error {
            DomainFixtureGatewayError::DomainFixtureAlreadyExists(_) => UnexpectedError.into(),
            DomainFixtureGatewayError::Gateway(error) => error.into(),
            DomainFixtureGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl DeleteFixture {
    async fn execute(&self, input: DeleteFixtureInput) -> Result<(), DeleteFixtureError> {
        let user = self.authenticated_user()?;
        let fixture = self.retrieve_fixture(input.fixture_id).await?;
        let project = self.project_of_fixture(&fixture).await?;
        self.ensure_can_write(&project, &user).await?;
        project.ensure_is_not_archived()?;
        let fixtures = self
            .domain_fixture_gateway
            .find_by_project(&project)
            .await?;
        fixture.ensure_is_not_linked_by_another_fixture(&fixtures)?;
        self.domain_fixture_gateway.delete(&fixture).await?;

        Ok(())
    }

    fn authenticated_user(&self) -> Result<User, DeleteFixtureError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_fixture(
        &self,
        fixture_id: Uuid,
    ) -> Result<DomainFixture, DeleteFixtureError> {
        self.domain_fixture_gateway
            .find_one_by_id(fixture_id)
            .await?
            .ok_or_else(|| DomainFixtureNotFoundError.into())
    }

    async fn project_of_fixture(
        &self,
        fixture: &DomainFixture,
    ) -> Result<Project, DeleteFixtureError> {
        Ok(self
            .project_gateway
            .find_one_by_fixture(fixture)
            .await?
            .ok_or(UnexpectedError)?)
    }

    async fn ensure_can_write(
        &self,
        project: &Project,
        user: &User,
    ) -> Result<(), DeleteFixtureError> {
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
