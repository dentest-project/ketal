use crate::business::entities::organization_issue_tracker::IssueTracker;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OrganizationIssueTrackerOutput {
    pub id: String,
    pub issue_tracker: IssueTracker,
    pub api_url: String,
    pub user_identifier: String,
    pub access_token: String,
}
