use crate::business::entities::organization_issue_tracker::IssueTracker;
use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct ConfigureOrganizationIssueTrackerInput {
    pub organization_id: Uuid,
    pub issue_tracker: IssueTracker,
    #[transform(trim)]
    #[validate(length(min = 1, max = 255))]
    pub api_url: String,
    #[transform(trim)]
    #[validate(length(max = 255))]
    pub user_identifier: String,
    #[transform(trim)]
    #[validate(length(min = 1, max = 255))]
    pub access_token: String,
}
