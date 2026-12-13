use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct UnlinkIssueInput {
    pub feature_id: Uuid,
    pub issue_id: Uuid,
}
