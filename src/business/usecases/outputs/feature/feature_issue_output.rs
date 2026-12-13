use crate::business::entities::organization_issue_tracker::IssueTracker;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FeatureIssueOutput {
    pub id: String,
    pub issue_tracker: IssueTracker,
    pub link: String,
}
