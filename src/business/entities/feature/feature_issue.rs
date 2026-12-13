use crate::business::entities::organization_issue_tracker::IssueTracker;
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeatureIssue {
    pub(super) id: Uuid,
    pub(in crate::business::entities) issue_tracker: IssueTracker,
    pub(in crate::business::entities) link: String,
}
