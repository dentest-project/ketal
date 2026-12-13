#[cfg(test)]
pub mod in_memory_organization_issue_tracker_gateway;
pub mod sqlx_organization_issue_tracker_gateway;

#[cfg(test)]
pub use in_memory_organization_issue_tracker_gateway::InMemoryOrganizationIssueTrackerGateway;
pub use sqlx_organization_issue_tracker_gateway::SqlxOrganizationIssueTrackerGateway;

use super::{IssueTracker, OrganizationIssueTracker};
use crate::business::{
    entities::{feature::FeatureIssue, organization::Organization, project::Project},
    error::{GatewayError, UnexpectedError},
};
use std::{future::Future, pin::Pin};

#[derive(Debug, thiserror::Error)]
pub enum OrganizationIssueTrackerGatewayError {
    #[error(transparent)]
    Gateway(#[from] GatewayError),
    #[error(transparent)]
    Unexpected(#[from] UnexpectedError),
}

pub type GatewayFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, OrganizationIssueTrackerGatewayError>> + Send + 'a>>;

pub trait OrganizationIssueTrackerGateway: Send + Sync {
    fn find_one_by_organization_and_issue_tracker<'a>(
        &'a self,
        organization: &'a Organization,
        issue_tracker: IssueTracker,
    ) -> GatewayFuture<'a, Option<OrganizationIssueTracker>>;
    fn find_one_for_issue_of<'a>(
        &'a self,
        project: &'a Project,
        issue: &'a FeatureIssue,
    ) -> GatewayFuture<'a, Option<OrganizationIssueTracker>> {
        Box::pin(async move {
            match &project.organization {
                Some(organization) => {
                    self.find_one_by_organization_and_issue_tracker(
                        organization,
                        issue.issue_tracker,
                    )
                    .await
                }
                None => Ok(None),
            }
        })
    }
    fn find_by_organization<'a>(
        &'a self,
        organization: &'a Organization,
    ) -> GatewayFuture<'a, Vec<OrganizationIssueTracker>>;
    fn save<'a>(&'a self, tracker: &'a OrganizationIssueTracker) -> GatewayFuture<'a, ()>;
    fn delete<'a>(&'a self, tracker: &'a OrganizationIssueTracker) -> GatewayFuture<'a, ()>;
}
