pub mod issue_tracker_client;
pub mod organization_issue_tracker_builder;
pub mod organization_issue_tracker_gateway;
pub mod organization_issue_tracker_presenter;

pub use organization_issue_tracker_builder::OrganizationIssueTrackerBuilder;

use super::organization::Organization;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IssueTracker {
    Jira,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrganizationIssueTracker {
    pub(super) id: Uuid,
    organization: Organization,
    issue_tracker: IssueTracker,
    api_url: String,
    user_identifier: String,
    access_token: String,
}

impl OrganizationIssueTracker {
    pub(crate) fn reconfigure(
        &mut self,
        api_url: String,
        user_identifier: String,
        access_token: String,
    ) {
        self.api_url = api_url;
        self.user_identifier = user_identifier;
        self.access_token = access_token;
    }
}
