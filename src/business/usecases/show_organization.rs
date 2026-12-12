mod default_show_organization;
mod show_organization_input;

use crate::business::{
    RequestContext,
    entities::{
        organization::{
            Organization,
            organization_gateway::{OrganizationGateway, OrganizationGatewayError},
            organization_presenter::OrganizationSeenBy,
        },
        organization_issue_tracker::{
            OrganizationIssueTracker,
            organization_issue_tracker_gateway::{
                OrganizationIssueTrackerGateway, OrganizationIssueTrackerGatewayError,
            },
        },
        organization_user::{
            OrganizationUser,
            organization_user_gateway::{OrganizationUserGateway, OrganizationUserGatewayError},
        },
    },
    error::{GatewayError, OrganizationNotFoundError, UnexpectedError, use_case_error},
    usecases::outputs::organization::OrganizationOverviewOutput,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;

pub use show_organization_input::ShowOrganizationInput;

pub struct ShowOrganization {
    organization_gateway: Arc<dyn OrganizationGateway>,
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    organization_issue_tracker_gateway: Arc<dyn OrganizationIssueTrackerGateway>,
}

use_case_error! {
    pub enum ShowOrganizationError {
        OrganizationNotFound(OrganizationNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationGatewayError> for ShowOrganizationError {
    fn from(error: OrganizationGatewayError) -> Self {
        match error {
            OrganizationGatewayError::OrganizationAlreadyExists(_) => UnexpectedError.into(),
            OrganizationGatewayError::Gateway(error) => error.into(),
            OrganizationGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<OrganizationUserGatewayError> for ShowOrganizationError {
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
impl From<OrganizationIssueTrackerGatewayError> for ShowOrganizationError {
    fn from(error: OrganizationIssueTrackerGatewayError) -> Self {
        match error {
            OrganizationIssueTrackerGatewayError::Gateway(error) => error.into(),
            OrganizationIssueTrackerGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase]
impl ShowOrganization {
    async fn execute(
        &self,
        input: ShowOrganizationInput,
    ) -> Result<OrganizationOverviewOutput, ShowOrganizationError> {
        let organization = self
            .retrieve_organization_by_slug(&input.organization_slug)
            .await?;
        let membership = self.membership_of_requester(&organization).await?;
        let issue_trackers = self.retrieve_issue_trackers(&organization).await?;

        Ok(OrganizationSeenBy {
            organization: &organization,
            membership: membership.as_ref(),
            issue_trackers: &issue_trackers,
        }
        .into())
    }

    async fn retrieve_organization_by_slug(
        &self,
        slug: &str,
    ) -> Result<Organization, ShowOrganizationError> {
        self.organization_gateway
            .find_one_by_slug(slug)
            .await?
            .ok_or_else(|| OrganizationNotFoundError.into())
    }

    async fn membership_of_requester(
        &self,
        organization: &Organization,
    ) -> Result<Option<OrganizationUser>, ShowOrganizationError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        match &context.user {
            Some(user) => Ok(self
                .organization_user_gateway
                .find_one_by_organization_and_user(organization, user)
                .await?),
            None => Ok(None),
        }
    }

    async fn retrieve_issue_trackers(
        &self,
        organization: &Organization,
    ) -> Result<Vec<OrganizationIssueTracker>, ShowOrganizationError> {
        Ok(self
            .organization_issue_tracker_gateway
            .find_by_organization(organization)
            .await?)
    }
}
