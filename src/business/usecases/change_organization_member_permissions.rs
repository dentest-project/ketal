mod change_organization_member_permissions_input;
mod default_change_organization_member_permissions;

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
            user::{
                User,
                user_gateway::{UserGateway, UserGatewayError},
            },
        },
        error::{
            GatewayError, OrganizationArchivedError, OrganizationNeedsAnAdministratorError,
            OrganizationNotFoundError, UnexpectedError,
            UserNotAllowedToAdministrateOrganizationError, UserNotFoundError,
            UserNotPartOfOrganizationError, use_case_error,
        },
        usecases::outputs::organization_user::OrganizationMemberOutput,
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use change_organization_member_permissions_input::ChangeOrganizationMemberPermissionsInput;

pub struct ChangeOrganizationMemberPermissions {
    user_gateway: Arc<dyn UserGateway>,
    organization_gateway: Arc<dyn OrganizationGateway>,
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
}

use_case_error! {
    pub enum ChangeOrganizationMemberPermissionsError {
        OrganizationArchived(OrganizationArchivedError),
        OrganizationNeedsAnAdministrator(OrganizationNeedsAnAdministratorError),
        UserNotAllowedToAdministrateOrganization(UserNotAllowedToAdministrateOrganizationError),
        UserNotPartOfOrganization(UserNotPartOfOrganizationError),
        OrganizationNotFound(OrganizationNotFoundError),
        UserNotFound(UserNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<UserGatewayError> for ChangeOrganizationMemberPermissionsError {
    fn from(error: UserGatewayError) -> Self {
        match error {
            UserGatewayError::Gateway(error) => error.into(),
            UserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<OrganizationGatewayError> for ChangeOrganizationMemberPermissionsError {
    fn from(error: OrganizationGatewayError) -> Self {
        match error {
            OrganizationGatewayError::OrganizationAlreadyExists(_) => UnexpectedError.into(),
            OrganizationGatewayError::Gateway(error) => error.into(),
            OrganizationGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<OrganizationUserGatewayError> for ChangeOrganizationMemberPermissionsError {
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
impl ChangeOrganizationMemberPermissions {
    async fn execute(
        &self,
        input: ChangeOrganizationMemberPermissionsInput,
    ) -> Result<OrganizationMemberOutput, ChangeOrganizationMemberPermissionsError> {
        let user = self.authenticated_user()?;
        let organization = self.retrieve_organization(input.organization_id).await?;
        self.ensure_administrates_organization(&organization, &user)
            .await?;
        organization.ensure_is_not_archived()?;
        let member = self.retrieve_user(input.user_id).await?;
        let mut membership = self.organization_membership(&organization, &member).await?;
        let members = self.retrieve_members(&organization).await?;
        membership.change_permissions(input.permissions, &members)?;
        self.save_membership(&membership).await?;

        Ok((&membership).into())
    }

    fn authenticated_user(&self) -> Result<User, ChangeOrganizationMemberPermissionsError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_organization(
        &self,
        organization_id: Uuid,
    ) -> Result<Organization, ChangeOrganizationMemberPermissionsError> {
        self.organization_gateway
            .find_one_by_id(organization_id)
            .await?
            .ok_or_else(|| OrganizationNotFoundError.into())
    }

    async fn ensure_administrates_organization(
        &self,
        organization: &Organization,
        user: &User,
    ) -> Result<(), ChangeOrganizationMemberPermissionsError> {
        let membership = self
            .organization_user_gateway
            .find_one_by_organization_and_user(organization, user)
            .await?
            .ok_or(UserNotAllowedToAdministrateOrganizationError)?;
        membership.ensure_can_administrate()?;

        Ok(())
    }

    async fn retrieve_user(
        &self,
        user_id: Uuid,
    ) -> Result<User, ChangeOrganizationMemberPermissionsError> {
        self.user_gateway
            .find_one_by_id(user_id)
            .await?
            .ok_or_else(|| UserNotFoundError.into())
    }

    async fn organization_membership(
        &self,
        organization: &Organization,
        user: &User,
    ) -> Result<OrganizationUser, ChangeOrganizationMemberPermissionsError> {
        self.organization_user_gateway
            .find_one_by_organization_and_user(organization, user)
            .await?
            .ok_or_else(|| UserNotPartOfOrganizationError.into())
    }

    async fn retrieve_members(
        &self,
        organization: &Organization,
    ) -> Result<Vec<OrganizationUser>, ChangeOrganizationMemberPermissionsError> {
        Ok(self
            .organization_user_gateway
            .find_by_organization(organization)
            .await?)
    }
    async fn save_membership(
        &self,
        membership: &OrganizationUser,
    ) -> Result<(), ChangeOrganizationMemberPermissionsError> {
        Ok(self.organization_user_gateway.update(membership).await?)
    }
}
