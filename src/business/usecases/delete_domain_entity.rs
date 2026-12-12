mod default_delete_domain_entity;
mod delete_domain_entity_input;

use crate::{
    business::{
        RequestContext,
        entities::{
            domain_entity::{
                DomainEntity,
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
            DomainEntityNotFoundError, GatewayError, ProjectArchivedError, UnexpectedError,
            UserNotAllowedToWriteInProjectError, use_case_error,
        },
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use delete_domain_entity_input::DeleteDomainEntityInput;

pub struct DeleteDomainEntity {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    domain_entity_gateway: Arc<dyn DomainEntityGateway>,
}

use_case_error! {
    pub enum DeleteDomainEntityError {
        ProjectArchived(ProjectArchivedError),
        UserNotAllowedToWriteInProject(UserNotAllowedToWriteInProjectError),
        DomainEntityNotFound(DomainEntityNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for DeleteDomainEntityError {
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
impl From<ProjectGatewayError> for DeleteDomainEntityError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for DeleteDomainEntityError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<DomainEntityGatewayError> for DeleteDomainEntityError {
    fn from(error: DomainEntityGatewayError) -> Self {
        match error {
            DomainEntityGatewayError::DomainEntityAlreadyExists(_) => UnexpectedError.into(),
            DomainEntityGatewayError::Gateway(error) => error.into(),
            DomainEntityGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl DeleteDomainEntity {
    async fn execute(&self, input: DeleteDomainEntityInput) -> Result<(), DeleteDomainEntityError> {
        let user = self.authenticated_user()?;
        let entity = self.retrieve_domain_entity(input.domain_entity_id).await?;
        let project = self.project_of_domain_entity(&entity).await?;
        self.ensure_can_write(&project, &user).await?;
        project.ensure_is_not_archived()?;
        self.domain_entity_gateway.delete(&entity).await?;

        Ok(())
    }

    fn authenticated_user(&self) -> Result<User, DeleteDomainEntityError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_domain_entity(
        &self,
        domain_entity_id: Uuid,
    ) -> Result<DomainEntity, DeleteDomainEntityError> {
        self.domain_entity_gateway
            .find_one_by_id(domain_entity_id)
            .await?
            .ok_or_else(|| DomainEntityNotFoundError.into())
    }

    async fn project_of_domain_entity(
        &self,
        entity: &DomainEntity,
    ) -> Result<Project, DeleteDomainEntityError> {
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
    ) -> Result<(), DeleteDomainEntityError> {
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
