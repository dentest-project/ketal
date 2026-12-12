mod default_remodel_domain_entity;
mod remodel_domain_entity_input;

use crate::{
    business::{
        RequestContext,
        entities::{
            domain_entity::{
                DomainEntity,
                domain_entity_gateway::{DomainEntityGateway, DomainEntityGatewayError},
            },
            domain_fixture::domain_fixture_gateway::{
                DomainFixtureGateway, DomainFixtureGatewayError,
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
            DomainEntityAlreadyExistsError, DomainEntityNotFoundError, GatewayError,
            IncompatibleDomainSchemaError, InvalidDomainEntityError, ProjectArchivedError,
            UnexpectedError, UserNotAllowedToWriteInProjectError, use_case_error,
        },
        usecases::{
            inputs::{DomainAssociationInput, DomainPropertyInput},
            outputs::domain_entity::DomainEntityOutput,
        },
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use remodel_domain_entity_input::RemodelDomainEntityInput;

pub struct RemodelDomainEntity {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    domain_entity_gateway: Arc<dyn DomainEntityGateway>,
    domain_fixture_gateway: Arc<dyn DomainFixtureGateway>,
}

use_case_error! {
    pub enum RemodelDomainEntityError {
        ProjectArchived(ProjectArchivedError),
        UserNotAllowedToWriteInProject(UserNotAllowedToWriteInProjectError),
        InvalidDomainEntity(InvalidDomainEntityError),
        IncompatibleDomainSchema(IncompatibleDomainSchemaError),
        DomainEntityAlreadyExists(DomainEntityAlreadyExistsError),
        DomainEntityNotFound(DomainEntityNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for RemodelDomainEntityError {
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
impl From<ProjectGatewayError> for RemodelDomainEntityError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for RemodelDomainEntityError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<DomainEntityGatewayError> for RemodelDomainEntityError {
    fn from(error: DomainEntityGatewayError) -> Self {
        match error {
            DomainEntityGatewayError::DomainEntityAlreadyExists(error) => error.into(),
            DomainEntityGatewayError::Gateway(error) => error.into(),
            DomainEntityGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<DomainFixtureGatewayError> for RemodelDomainEntityError {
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
impl RemodelDomainEntity {
    async fn execute(
        &self,
        input: RemodelDomainEntityInput,
    ) -> Result<DomainEntityOutput, RemodelDomainEntityError> {
        let user = self.authenticated_user()?;
        let mut entity = self.retrieve_domain_entity(input.domain_entity_id).await?;
        let project = self.project_of_domain_entity(&entity).await?;
        self.ensure_can_write(&project, &user).await?;
        project.ensure_is_not_archived()?;
        let entities = self.domain_entity_gateway.find_by_project(&project).await?;
        let fixtures = self
            .domain_fixture_gateway
            .find_by_project(&project)
            .await?;
        entity.remodel(
            input.name,
            input.description.unwrap_or_default(),
            input
                .properties
                .into_iter()
                .map(DomainPropertyInput::into_property)
                .collect(),
            input
                .associations
                .into_iter()
                .map(DomainAssociationInput::into_association)
                .collect(),
        );
        entity.ensure_is_well_formed(&entities)?;
        entity.ensure_fixtures_still_conform(&entities, &fixtures)?;
        self.domain_entity_gateway.save(&entity).await?;

        Ok(DomainEntityOutput::of(&entity, &entities))
    }

    fn authenticated_user(&self) -> Result<User, RemodelDomainEntityError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_domain_entity(
        &self,
        domain_entity_id: Uuid,
    ) -> Result<DomainEntity, RemodelDomainEntityError> {
        self.domain_entity_gateway
            .find_one_by_id(domain_entity_id)
            .await?
            .ok_or_else(|| DomainEntityNotFoundError.into())
    }

    async fn project_of_domain_entity(
        &self,
        entity: &DomainEntity,
    ) -> Result<Project, RemodelDomainEntityError> {
        Ok(self
            .project_gateway
            .find_one_by_domain_entity(entity)
            .await?
            .ok_or(UnexpectedError)?)
    }

    async fn ensure_can_write(
        &self,
        project: &Project,
        user: &User,
    ) -> Result<(), RemodelDomainEntityError> {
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
