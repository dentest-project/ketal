#[cfg(test)]
pub mod fake_issue_tracker_client;
pub mod jira_issue_tracker_client;

#[cfg(test)]
pub(crate) use fake_issue_tracker_client::FakeIssueTrackerClient;
pub use jira_issue_tracker_client::JiraIssueTrackerClient;

use super::OrganizationIssueTracker;
use crate::business::{
    entities::feature::{Feature, FeatureIssue},
    error::IssueSynchronizationFailedError,
};
use std::{future::Future, pin::Pin};

pub type ClientFuture<'a> =
    Pin<Box<dyn Future<Output = Result<(), IssueSynchronizationFailedError>> + Send + 'a>>;

pub trait IssueTrackerClient: Send + Sync {
    fn synchronize<'a>(
        &'a self,
        tracker: &'a OrganizationIssueTracker,
        issue: &'a FeatureIssue,
        feature: &'a Feature,
    ) -> ClientFuture<'a>;
}
