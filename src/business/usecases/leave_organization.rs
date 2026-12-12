mod default_leave_organization;
mod leave_organization_input;

use crate::{
    business::{
        RequestContext,
        entities::{
            organization::{
                Organization,
                organization_gateway::{OrganizationGateway, OrganizationGatewayError},
            },
            organization_user::{
                OrganizationUser,
                organization_user_gateway::{
                    OrganizationUserGateway, OrganizationUserGatewayError,
                },
            },
            user::User,
        },
        error::{
            GatewayError, OrganizationNeedsAnAdministratorError, OrganizationNotFoundError,
            UnexpectedError, UserNotPartOfOrganizationError, use_case_error,
        },
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use leave_organization_input::LeaveOrganizationInput;

pub struct LeaveOrganization {
    organization_gateway: Arc<dyn OrganizationGateway>,
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
}

use_case_error! {
    pub enum LeaveOrganizationError {
        OrganizationNeedsAnAdministrator(OrganizationNeedsAnAdministratorError),
        UserNotPartOfOrganization(UserNotPartOfOrganizationError),
        OrganizationNotFound(OrganizationNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationGatewayError> for LeaveOrganizationError {
    fn from(error: OrganizationGatewayError) -> Self {
        match error {
            OrganizationGatewayError::OrganizationAlreadyExists(_) => UnexpectedError.into(),
            OrganizationGatewayError::Gateway(error) => error.into(),
            OrganizationGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<OrganizationUserGatewayError> for LeaveOrganizationError {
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
impl LeaveOrganization {
    async fn execute(&self, input: LeaveOrganizationInput) -> Result<(), LeaveOrganizationError> {
        let user = self.authenticated_user()?;
        let organization = self.retrieve_organization(input.organization_id).await?;
        let membership = self.organization_membership(&organization, &user).await?;
        let members = self.retrieve_members(&organization).await?;
        membership.ensure_can_be_removed_from(&members)?;
        self.remove_membership(&membership).await?;

        Ok(())
    }

    fn authenticated_user(&self) -> Result<User, LeaveOrganizationError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_organization(
        &self,
        organization_id: Uuid,
    ) -> Result<Organization, LeaveOrganizationError> {
        self.organization_gateway
            .find_one_by_id(organization_id)
            .await?
            .ok_or_else(|| OrganizationNotFoundError.into())
    }

    async fn organization_membership(
        &self,
        organization: &Organization,
        user: &User,
    ) -> Result<OrganizationUser, LeaveOrganizationError> {
        self.organization_user_gateway
            .find_one_by_organization_and_user(organization, user)
            .await?
            .ok_or_else(|| UserNotPartOfOrganizationError.into())
    }

    async fn retrieve_members(
        &self,
        organization: &Organization,
    ) -> Result<Vec<OrganizationUser>, LeaveOrganizationError> {
        Ok(self
            .organization_user_gateway
            .find_by_organization(organization)
            .await?)
    }
    async fn remove_membership(
        &self,
        membership: &OrganizationUser,
    ) -> Result<(), LeaveOrganizationError> {
        Ok(self.organization_user_gateway.delete(membership).await?)
    }
}
