mod default_unarchive_organization;
mod unarchive_organization_input;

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
            GatewayError, OrganizationNotArchivedError, OrganizationNotFoundError, UnexpectedError,
            UserNotAllowedToAdministrateOrganizationError, use_case_error,
        },
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use unarchive_organization_input::UnarchiveOrganizationInput;

pub struct UnarchiveOrganization {
    organization_gateway: Arc<dyn OrganizationGateway>,
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
}

use_case_error! {
    pub enum UnarchiveOrganizationError {
        UserNotAllowedToAdministrateOrganization(UserNotAllowedToAdministrateOrganizationError),
        OrganizationNotArchived(OrganizationNotArchivedError),
        OrganizationNotFound(OrganizationNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationGatewayError> for UnarchiveOrganizationError {
    fn from(error: OrganizationGatewayError) -> Self {
        match error {
            OrganizationGatewayError::OrganizationAlreadyExists(_) => UnexpectedError.into(),
            OrganizationGatewayError::Gateway(error) => error.into(),
            OrganizationGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<OrganizationUserGatewayError> for UnarchiveOrganizationError {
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
impl UnarchiveOrganization {
    async fn execute(
        &self,
        input: UnarchiveOrganizationInput,
    ) -> Result<(), UnarchiveOrganizationError> {
        let user = self.authenticated_user()?;
        let mut organization = self.retrieve_organization(input.organization_id).await?;
        self.ensure_administrates_organization(&organization, &user)
            .await?;
        organization.unarchive()?;
        self.save_organization(&organization).await?;

        Ok(())
    }

    fn authenticated_user(&self) -> Result<User, UnarchiveOrganizationError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_organization(
        &self,
        organization_id: Uuid,
    ) -> Result<Organization, UnarchiveOrganizationError> {
        self.organization_gateway
            .find_one_by_id(organization_id)
            .await?
            .ok_or_else(|| OrganizationNotFoundError.into())
    }

    async fn ensure_administrates_organization(
        &self,
        organization: &Organization,
        user: &User,
    ) -> Result<(), UnarchiveOrganizationError> {
        let membership = self
            .organization_user_gateway
            .find_one_by_organization_and_user(organization, user)
            .await?
            .ok_or(UserNotAllowedToAdministrateOrganizationError)?;
        membership.ensure_can_administrate()?;

        Ok(())
    }

    async fn save_organization(
        &self,
        organization: &Organization,
    ) -> Result<(), UnarchiveOrganizationError> {
        Ok(self.organization_gateway.save(organization).await?)
    }
}
