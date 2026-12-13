use super::SynchronizeIssue;
use crate::wiring;

impl Default for SynchronizeIssue {
    fn default() -> Self {
        Self {
            organization_user_gateway: wiring::organization_user_gateway(),
            project_gateway: wiring::project_gateway(),
            project_user_gateway: wiring::project_user_gateway(),
            feature_gateway: wiring::feature_gateway(),
            organization_issue_tracker_gateway: wiring::organization_issue_tracker_gateway(),
            issue_tracker_client: wiring::issue_tracker_client(),
        }
    }
}
