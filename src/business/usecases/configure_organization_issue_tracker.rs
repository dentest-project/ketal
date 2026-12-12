mod configure_organization_issue_tracker_input;
mod default_configure_organization_issue_tracker;

use crate::{
    business::{
        RelationshipBuilder, RequestContext,
        entities::{
            organization::{
                Organization,
                organization_gateway::{OrganizationGateway, OrganizationGatewayError},
            },
            organization_issue_tracker::{
                IssueTracker, OrganizationIssueTracker, OrganizationIssueTrackerBuilder,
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
            GatewayError, OrganizationArchivedError, OrganizationNotFoundError, UnexpectedError,
            UserNotAllowedToAdministrateOrganizationError, use_case_error,
        },
        usecases::outputs::organization_issue_tracker::OrganizationIssueTrackerOutput,
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use configure_organization_issue_tracker_input::ConfigureOrganizationIssueTrackerInput;

pub struct ConfigureOrganizationIssueTracker {
    organization_gateway: Arc<dyn OrganizationGateway>,
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    organization_issue_tracker_gateway: Arc<dyn OrganizationIssueTrackerGateway>,
}

use_case_error! {
    pub enum ConfigureOrganizationIssueTrackerError {
        OrganizationArchived(OrganizationArchivedError),
        UserNotAllowedToAdministrateOrganization(UserNotAllowedToAdministrateOrganizationError),
        OrganizationNotFound(OrganizationNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationGatewayError> for ConfigureOrganizationIssueTrackerError {
    fn from(error: OrganizationGatewayError) -> Self {
        match error {
            OrganizationGatewayError::OrganizationAlreadyExists(_) => UnexpectedError.into(),
            OrganizationGatewayError::Gateway(error) => error.into(),
            OrganizationGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<OrganizationUserGatewayError> for ConfigureOrganizationIssueTrackerError {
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
impl From<OrganizationIssueTrackerGatewayError> for ConfigureOrganizationIssueTrackerError {
    fn from(error: OrganizationIssueTrackerGatewayError) -> Self {
        match error {
            OrganizationIssueTrackerGatewayError::Gateway(error) => error.into(),
            OrganizationIssueTrackerGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl ConfigureOrganizationIssueTracker {
    async fn execute(
        &self,
        input: ConfigureOrganizationIssueTrackerInput,
    ) -> Result<OrganizationIssueTrackerOutput, ConfigureOrganizationIssueTrackerError> {
        let user = self.authenticated_user()?;
        let organization = self.retrieve_organization(input.organization_id).await?;
        self.ensure_administrates_organization(&organization, &user)
            .await?;
        organization.ensure_is_not_archived()?;
        let configuration = match self
            .retrieve_configuration(&organization, input.issue_tracker)
            .await?
        {
            Some(mut configuration) => {
                configuration.reconfigure(input.api_url, input.user_identifier, input.access_token);
                configuration
            }
            None => OrganizationIssueTrackerBuilder::between(&organization, &input.issue_tracker)
                .reachable_at(input.api_url)
                .authenticated_as(input.user_identifier, input.access_token)
                .build(),
        };
        self.save_configuration(&configuration).await?;

        Ok((&configuration).into())
    }

    fn authenticated_user(&self) -> Result<User, ConfigureOrganizationIssueTrackerError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_organization(
        &self,
        organization_id: Uuid,
    ) -> Result<Organization, ConfigureOrganizationIssueTrackerError> {
        self.organization_gateway
            .find_one_by_id(organization_id)
            .await?
            .ok_or_else(|| OrganizationNotFoundError.into())
    }

    async fn ensure_administrates_organization(
        &self,
        organization: &Organization,
        user: &User,
    ) -> Result<(), ConfigureOrganizationIssueTrackerError> {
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
    ) -> Result<Option<OrganizationIssueTracker>, ConfigureOrganizationIssueTrackerError> {
        Ok(self
            .organization_issue_tracker_gateway
            .find_one_by_organization_and_issue_tracker(organization, issue_tracker)
            .await?)
    }

    async fn save_configuration(
        &self,
        configuration: &OrganizationIssueTracker,
    ) -> Result<(), ConfigureOrganizationIssueTrackerError> {
        Ok(self
            .organization_issue_tracker_gateway
            .save(configuration)
            .await?)
    }
}
