mod default_list_organization_issue_trackers;
mod list_organization_issue_trackers_input;

use crate::{
    business::{
        RequestContext,
        entities::{
            organization::{
                Organization,
                organization_gateway::{OrganizationGateway, OrganizationGatewayError},
            },
            organization_issue_tracker::{
                OrganizationIssueTracker,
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
            GatewayError, OrganizationNotFoundError, UnexpectedError,
            UserNotAllowedToAdministrateOrganizationError, use_case_error,
        },
        usecases::outputs::organization_issue_tracker::OrganizationIssueTrackerListOutput,
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use list_organization_issue_trackers_input::ListOrganizationIssueTrackersInput;

pub struct ListOrganizationIssueTrackers {
    organization_gateway: Arc<dyn OrganizationGateway>,
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    organization_issue_tracker_gateway: Arc<dyn OrganizationIssueTrackerGateway>,
}

use_case_error! {
    pub enum ListOrganizationIssueTrackersError {
        UserNotAllowedToAdministrateOrganization(UserNotAllowedToAdministrateOrganizationError),
        OrganizationNotFound(OrganizationNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationGatewayError> for ListOrganizationIssueTrackersError {
    fn from(error: OrganizationGatewayError) -> Self {
        match error {
            OrganizationGatewayError::OrganizationAlreadyExists(_) => UnexpectedError.into(),
            OrganizationGatewayError::Gateway(error) => error.into(),
            OrganizationGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<OrganizationUserGatewayError> for ListOrganizationIssueTrackersError {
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
impl From<OrganizationIssueTrackerGatewayError> for ListOrganizationIssueTrackersError {
    fn from(error: OrganizationIssueTrackerGatewayError) -> Self {
        match error {
            OrganizationIssueTrackerGatewayError::Gateway(error) => error.into(),
            OrganizationIssueTrackerGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl ListOrganizationIssueTrackers {
    async fn execute(
        &self,
        input: ListOrganizationIssueTrackersInput,
    ) -> Result<OrganizationIssueTrackerListOutput, ListOrganizationIssueTrackersError> {
        let user = self.authenticated_user()?;
        let organization = self.retrieve_organization(input.organization_id).await?;
        self.ensure_administrates_organization(&organization, &user)
            .await?;
        let issue_trackers = self.retrieve_issue_trackers(&organization).await?;

        Ok(issue_trackers.as_slice().into())
    }

    fn authenticated_user(&self) -> Result<User, ListOrganizationIssueTrackersError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_organization(
        &self,
        organization_id: Uuid,
    ) -> Result<Organization, ListOrganizationIssueTrackersError> {
        self.organization_gateway
            .find_one_by_id(organization_id)
            .await?
            .ok_or_else(|| OrganizationNotFoundError.into())
    }

    async fn ensure_administrates_organization(
        &self,
        organization: &Organization,
        user: &User,
    ) -> Result<(), ListOrganizationIssueTrackersError> {
        let membership = self
            .organization_user_gateway
            .find_one_by_organization_and_user(organization, user)
            .await?
            .ok_or(UserNotAllowedToAdministrateOrganizationError)?;
        membership.ensure_can_administrate()?;

        Ok(())
    }

    async fn retrieve_issue_trackers(
        &self,
        organization: &Organization,
    ) -> Result<Vec<OrganizationIssueTracker>, ListOrganizationIssueTrackersError> {
        Ok(self
            .organization_issue_tracker_gateway
            .find_by_organization(organization)
            .await?)
    }
}
