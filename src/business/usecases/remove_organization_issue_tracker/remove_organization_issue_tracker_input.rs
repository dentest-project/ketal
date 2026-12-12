use crate::business::entities::organization_issue_tracker::IssueTracker;
use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct RemoveOrganizationIssueTrackerInput {
    pub organization_id: Uuid,
    pub issue_tracker: IssueTracker,
}
