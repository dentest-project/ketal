mod create_domain_entity_input;
mod default_create_domain_entity;

use crate::{
    business::{
        OwnedEntityBuilder, RequestContext,
        entities::{
            domain_entity::{
                DomainEntityBuilder,
                domain_entity_gateway::{DomainEntityGateway, DomainEntityGatewayError},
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
            DomainEntityAlreadyExistsError, GatewayError, InvalidDomainEntityError,
            ProjectArchivedError, ProjectNotFoundError, UnexpectedError,
            UserNotAllowedToWriteInProjectError, use_case_error,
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

pub use create_domain_entity_input::CreateDomainEntityInput;

pub struct CreateDomainEntity {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    domain_entity_gateway: Arc<dyn DomainEntityGateway>,
}

use_case_error! {
    pub enum CreateDomainEntityError {
        ProjectArchived(ProjectArchivedError),
        UserNotAllowedToWriteInProject(UserNotAllowedToWriteInProjectError),
        InvalidDomainEntity(InvalidDomainEntityError),
        DomainEntityAlreadyExists(DomainEntityAlreadyExistsError),
        ProjectNotFound(ProjectNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for CreateDomainEntityError {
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
impl From<ProjectGatewayError> for CreateDomainEntityError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for CreateDomainEntityError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<DomainEntityGatewayError> for CreateDomainEntityError {
    fn from(error: DomainEntityGatewayError) -> Self {
        match error {
            DomainEntityGatewayError::DomainEntityAlreadyExists(error) => error.into(),
            DomainEntityGatewayError::Gateway(error) => error.into(),
            DomainEntityGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl CreateDomainEntity {
    async fn execute(
        &self,
        input: CreateDomainEntityInput,
    ) -> Result<DomainEntityOutput, CreateDomainEntityError> {
        let user = self.authenticated_user()?;
        let project = self.retrieve_project(input.project_id).await?;
        self.ensure_can_write(&project, &user).await?;
        project.ensure_is_not_archived()?;
        let entities = self.domain_entity_gateway.find_by_project(&project).await?;
        let entity = DomainEntityBuilder::within(&project)
            .with_name(input.name)
            .with_description(input.description.unwrap_or_default())
            .with_properties(
                input
                    .properties
                    .into_iter()
                    .map(DomainPropertyInput::into_property)
                    .collect(),
            )
            .with_associations(
                input
                    .associations
                    .into_iter()
                    .map(DomainAssociationInput::into_association)
                    .collect(),
            )
            .build();
        entity.ensure_is_well_formed(&entities)?;
        self.domain_entity_gateway.save(&entity).await?;

        Ok(DomainEntityOutput::of(&entity, &entities))
    }

    fn authenticated_user(&self) -> Result<User, CreateDomainEntityError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_project(&self, project_id: Uuid) -> Result<Project, CreateDomainEntityError> {
        self.project_gateway
            .find_one_by_id(project_id)
            .await?
            .ok_or_else(|| ProjectNotFoundError.into())
    }

    async fn ensure_can_write(
        &self,
        project: &Project,
        user: &User,
    ) -> Result<(), CreateDomainEntityError> {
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
