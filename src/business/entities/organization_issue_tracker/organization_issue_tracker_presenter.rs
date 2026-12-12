use super::OrganizationIssueTracker;
use crate::business::usecases::outputs::organization_issue_tracker::{
    OrganizationIssueTrackerListOutput, OrganizationIssueTrackerOutput,
    OrganizationIssueTrackerSummaryOutput,
};

impl From<&OrganizationIssueTracker> for OrganizationIssueTrackerOutput {
    fn from(tracker: &OrganizationIssueTracker) -> Self {
        Self {
            id: tracker.id.to_string(),
            issue_tracker: tracker.issue_tracker,
            api_url: tracker.api_url.clone(),
            user_identifier: tracker.user_identifier.clone(),
            access_token: tracker.access_token.clone(),
        }
    }
}

impl From<&OrganizationIssueTracker> for OrganizationIssueTrackerSummaryOutput {
    fn from(tracker: &OrganizationIssueTracker) -> Self {
        Self {
            id: tracker.id.to_string(),
            issue_tracker: tracker.issue_tracker,
        }
    }
}

impl From<&[OrganizationIssueTracker]> for OrganizationIssueTrackerListOutput {
    fn from(trackers: &[OrganizationIssueTracker]) -> Self {
        Self(
            trackers
                .iter()
                .map(OrganizationIssueTrackerOutput::from)
                .collect(),
        )
    }
}
