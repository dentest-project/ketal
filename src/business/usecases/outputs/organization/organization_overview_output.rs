use crate::business::{
    entities::organization_user::OrganizationPermission,
    usecases::outputs::organization_issue_tracker::OrganizationIssueTrackerSummaryOutput,
};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OrganizationOverviewOutput {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub permissions: Vec<OrganizationPermission>,
    pub issue_trackers: Vec<OrganizationIssueTrackerSummaryOutput>,
    pub archived: bool,
}
