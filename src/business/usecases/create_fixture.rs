mod create_fixture_input;
mod default_create_fixture;

use crate::{
    business::{
        OwnedEntityBuilder, RequestContext,
        entities::{
            domain_entity::{
                DomainEntity,
                domain_entity_gateway::{DomainEntityGateway, DomainEntityGatewayError},
            },
            domain_fixture::{
                DomainFixtureBuilder,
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
            DomainEntityNotFoundError, DomainFixtureAlreadyExistsError, GatewayError,
            InvalidDomainFixtureError, ProjectArchivedError, ProjectNotFoundError, UnexpectedError,
            UserNotAllowedToWriteInProjectError, use_case_error,
        },
        usecases::{
            inputs::{AssociationValueInput, PropertyValueInput},
            outputs::domain_fixture::DomainFixtureOutput,
        },
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use create_fixture_input::CreateFixtureInput;

pub struct CreateFixture {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    domain_entity_gateway: Arc<dyn DomainEntityGateway>,
    domain_fixture_gateway: Arc<dyn DomainFixtureGateway>,
}

use_case_error! {
    pub enum CreateFixtureError {
        ProjectArchived(ProjectArchivedError),
        UserNotAllowedToWriteInProject(UserNotAllowedToWriteInProjectError),
        InvalidDomainFixture(InvalidDomainFixtureError),
        DomainFixtureAlreadyExists(DomainFixtureAlreadyExistsError),
        DomainEntityNotFound(DomainEntityNotFoundError),
        ProjectNotFound(ProjectNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for CreateFixtureError {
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
impl From<ProjectGatewayError> for CreateFixtureError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for CreateFixtureError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<DomainEntityGatewayError> for CreateFixtureError {
    fn from(error: DomainEntityGatewayError) -> Self {
        match error {
            DomainEntityGatewayError::DomainEntityAlreadyExists(_) => UnexpectedError.into(),
            DomainEntityGatewayError::Gateway(error) => error.into(),
            DomainEntityGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<DomainFixtureGatewayError> for CreateFixtureError {
    fn from(error: DomainFixtureGatewayError) -> Self {
        match error {
            DomainFixtureGatewayError::DomainFixtureAlreadyExists(error) => error.into(),
            DomainFixtureGatewayError::Gateway(error) => error.into(),
            DomainFixtureGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl CreateFixture {
    async fn execute(
        &self,
        input: CreateFixtureInput,
    ) -> Result<DomainFixtureOutput, CreateFixtureError> {
        let user = self.authenticated_user()?;
        let project = self.retrieve_project(input.project_id).await?;
        self.ensure_can_write(&project, &user).await?;
        project.ensure_is_not_archived()?;
        let entity = self.instantiated_entity(input.entity_id, &project).await?;
        let entities = self.domain_entity_gateway.find_by_project(&project).await?;
        let fixtures = self
            .domain_fixture_gateway
            .find_by_project(&project)
            .await?;
        let fixture = DomainFixtureBuilder::within(&project)
            .instantiating(&entity)
            .with_name(input.name)
            .with_property_values(
                input
                    .property_values
                    .into_iter()
                    .map(PropertyValueInput::into_value)
                    .collect(),
            )
            .with_association_values(
                input
                    .association_values
                    .into_iter()
                    .map(AssociationValueInput::into_value)
                    .collect(),
            )
            .build();
        fixture.ensure_conforms_to(&entity, &entities, &fixtures)?;
        self.domain_fixture_gateway.save(&fixture).await?;

        Ok(DomainFixtureOutput::of(&fixture, &entities, &fixtures))
    }

    fn authenticated_user(&self) -> Result<User, CreateFixtureError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_project(&self, project_id: Uuid) -> Result<Project, CreateFixtureError> {
        self.project_gateway
            .find_one_by_id(project_id)
            .await?
            .ok_or_else(|| ProjectNotFoundError.into())
    }

    async fn ensure_can_write(
        &self,
        project: &Project,
        user: &User,
    ) -> Result<(), CreateFixtureError> {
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

    async fn retrieve_domain_entity(
        &self,
        domain_entity_id: Uuid,
    ) -> Result<DomainEntity, CreateFixtureError> {
        self.domain_entity_gateway
            .find_one_by_id(domain_entity_id)
            .await?
            .ok_or_else(|| DomainEntityNotFoundError.into())
    }

    async fn instantiated_entity(
        &self,
        entity_id: Uuid,
        project: &Project,
    ) -> Result<DomainEntity, CreateFixtureError> {
        let entity = self.retrieve_domain_entity(entity_id).await?;
        if entity.belongs_to(project) {
            Ok(entity)
        } else {
            Err(DomainEntityNotFoundError.into())
        }
    }
}
