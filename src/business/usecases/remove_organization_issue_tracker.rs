mod default_remove_organization_issue_tracker;
mod remove_organization_issue_tracker_input;

use crate::{
    business::{
        RequestContext,
        entities::{
            organization::{
                Organization,
                organization_gateway::{OrganizationGateway, OrganizationGatewayError},
            },
            organization_issue_tracker::{
                IssueTracker, OrganizationIssueTracker,
                organization_issue_tracker_gateway::{
                    OrganizationIssueTrackerGateway, OrganizationIssueTrackerGatewayError,
                },
            },
            organization_user::organization_user_gateway::{
                OrganizationUserGateway, OrganizationUserGatewayError,
            },
            user::User,
        },
        error::{
            GatewayError, IssueTrackerConfigurationNotFoundError, OrganizationArchivedError,
            OrganizationNotFoundError, UnexpectedError,
            UserNotAllowedToAdministrateOrganizationError, use_case_error,
        },
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use remove_organization_issue_tracker_input::RemoveOrganizationIssueTrackerInput;

pub struct RemoveOrganizationIssueTracker {
    organization_gateway: Arc<dyn OrganizationGateway>,
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    organization_issue_tracker_gateway: Arc<dyn OrganizationIssueTrackerGateway>,
}

use_case_error! {
    pub enum RemoveOrganizationIssueTrackerError {
        OrganizationArchived(OrganizationArchivedError),
        UserNotAllowedToAdministrateOrganization(UserNotAllowedToAdministrateOrganizationError),
        IssueTrackerConfigurationNotFound(IssueTrackerConfigurationNotFoundError),
        OrganizationNotFound(OrganizationNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationGatewayError> for RemoveOrganizationIssueTrackerError {
    fn from(error: OrganizationGatewayError) -> Self {
        match error {
            OrganizationGatewayError::OrganizationAlreadyExists(_) => UnexpectedError.into(),
            OrganizationGatewayError::Gateway(error) => error.into(),
            OrganizationGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<OrganizationUserGatewayError> for RemoveOrganizationIssueTrackerError {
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
impl From<OrganizationIssueTrackerGatewayError> for RemoveOrganizationIssueTrackerError {
    fn from(error: OrganizationIssueTrackerGatewayError) -> Self {
        match error {
            OrganizationIssueTrackerGatewayError::Gateway(error) => error.into(),
            OrganizationIssueTrackerGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl RemoveOrganizationIssueTracker {
    async fn execute(
        &self,
        input: RemoveOrganizationIssueTrackerInput,
    ) -> Result<(), RemoveOrganizationIssueTrackerError> {
        let user = self.authenticated_user()?;
        let organization = self.retrieve_organization(input.organization_id).await?;
        self.ensure_administrates_organization(&organization, &user)
            .await?;
        organization.ensure_is_not_archived()?;
        let configuration = self
            .retrieve_configuration(&organization, input.issue_tracker)
            .await?;
        self.remove_configuration(&configuration).await?;

        Ok(())
    }

    fn authenticated_user(&self) -> Result<User, RemoveOrganizationIssueTrackerError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_organization(
        &self,
        organization_id: Uuid,
    ) -> Result<Organization, RemoveOrganizationIssueTrackerError> {
        self.organization_gateway
            .find_one_by_id(organization_id)
            .await?
            .ok_or_else(|| OrganizationNotFoundError.into())
    }

    async fn ensure_administrates_organization(
        &self,
        organization: &Organization,
        user: &User,
    ) -> Result<(), RemoveOrganizationIssueTrackerError> {
        let membership = self
            .organization_user_gateway
            .find_one_by_organization_and_user(organization, user)
            .await?
            .ok_or(UserNotAllowedToAdministrateOrganizationError)?;
        membership.ensure_can_administrate()?;

        Ok(())
    }

    async fn retrieve_configuration(
        &self,
        organization: &Organization,
        issue_tracker: IssueTracker,
    ) -> Result<OrganizationIssueTracker, RemoveOrganizationIssueTrackerError> {
        self.organization_issue_tracker_gateway
            .find_one_by_organization_and_issue_tracker(organization, issue_tracker)
            .await?
            .ok_or_else(|| IssueTrackerConfigurationNotFoundError.into())
    }

    async fn remove_configuration(
        &self,
        configuration: &OrganizationIssueTracker,
    ) -> Result<(), RemoveOrganizationIssueTrackerError> {
        Ok(self
            .organization_issue_tracker_gateway
            .delete(configuration)
            .await?)
    }
}
