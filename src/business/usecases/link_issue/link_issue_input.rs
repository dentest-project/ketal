use crate::business::entities::organization_issue_tracker::IssueTracker;
use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct LinkIssueInput {
    pub feature_id: Uuid,
    pub issue_tracker: IssueTracker,
    #[transform(trim)]
    #[validate(length(min = 1, max = 256))]
    pub link: String,
}
