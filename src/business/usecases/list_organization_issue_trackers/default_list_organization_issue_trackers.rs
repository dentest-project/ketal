use super::ListOrganizationIssueTrackers;
use crate::wiring;

impl Default for ListOrganizationIssueTrackers {
    fn default() -> Self {
        Self {
            organization_gateway: wiring::organization_gateway(),
            organization_user_gateway: wiring::organization_user_gateway(),
            organization_issue_tracker_gateway: wiring::organization_issue_tracker_gateway(),
        }
    }
}
