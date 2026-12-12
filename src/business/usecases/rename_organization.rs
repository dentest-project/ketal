mod default_rename_organization;
mod rename_organization_input;

use crate::{
    business::{
        RequestContext,
        entities::{
            organization::{
                Organization,
                organization_gateway::{OrganizationGateway, OrganizationGatewayError},
            },
            organization_user::organization_user_gateway::{
                OrganizationUserGateway, OrganizationUserGatewayError,
            },
            user::User,
        },
        error::{
            GatewayError, OrganizationAlreadyExistsError, OrganizationArchivedError,
            OrganizationNotFoundError, UnexpectedError,
            UserNotAllowedToAdministrateOrganizationError, use_case_error,
        },
        usecases::outputs::organization::OrganizationDetailedOutput,
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use rename_organization_input::RenameOrganizationInput;

pub struct RenameOrganization {
    organization_gateway: Arc<dyn OrganizationGateway>,
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
}

use_case_error! {
    pub enum RenameOrganizationError {
        OrganizationArchived(OrganizationArchivedError),
        UserNotAllowedToAdministrateOrganization(UserNotAllowedToAdministrateOrganizationError),
        OrganizationAlreadyExists(OrganizationAlreadyExistsError),
        OrganizationNotFound(OrganizationNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationGatewayError> for RenameOrganizationError {
    fn from(error: OrganizationGatewayError) -> Self {
        match error {
            OrganizationGatewayError::OrganizationAlreadyExists(error) => error.into(),
            OrganizationGatewayError::Gateway(error) => error.into(),
            OrganizationGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<OrganizationUserGatewayError> for RenameOrganizationError {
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

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl RenameOrganization {
    async fn execute(
        &self,
        input: RenameOrganizationInput,
    ) -> Result<OrganizationDetailedOutput, RenameOrganizationError> {
        let user = self.authenticated_user()?;
        let mut organization = self.retrieve_organization(input.organization_id).await?;
        self.ensure_administrates_organization(&organization, &user)
            .await?;
        organization.ensure_is_not_archived()?;
        self.ensure_name_is_not_used_by_another_organization(&organization, &input.name)
            .await?;
        organization.rename(input.name);
        self.save_organization(&organization).await?;

        Ok((&organization).into())
    }

    fn authenticated_user(&self) -> Result<User, RenameOrganizationError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_organization(
        &self,
        organization_id: Uuid,
    ) -> Result<Organization, RenameOrganizationError> {
        self.organization_gateway
            .find_one_by_id(organization_id)
            .await?
            .ok_or_else(|| OrganizationNotFoundError.into())
    }

    async fn ensure_administrates_organization(
        &self,
        organization: &Organization,
        user: &User,
    ) -> Result<(), RenameOrganizationError> {
        let membership = self
            .organization_user_gateway
            .find_one_by_organization_and_user(organization, user)
            .await?
            .ok_or(UserNotAllowedToAdministrateOrganizationError)?;
        membership.ensure_can_administrate()?;

        Ok(())
    }

    async fn ensure_name_is_not_used_by_another_organization(
        &self,
        organization: &Organization,
        name: &str,
    ) -> Result<(), RenameOrganizationError> {
        match self.organization_gateway.find_one_by_name(name).await? {
            Some(other) if other != *organization => Err(OrganizationAlreadyExistsError.into()),
            _ => Ok(()),
        }
    }

    async fn save_organization(
        &self,
        organization: &Organization,
    ) -> Result<(), RenameOrganizationError> {
        Ok(self.organization_gateway.save(organization).await?)
    }
}
