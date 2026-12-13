use crate::business::usecases::outputs::user::UserListItemOutput;
use serde::Serialize;
use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FeatureHistoryEntryOutput {
    pub id: String,
    pub event: String,
    pub details: Value,
    pub happened_at: String,
    pub author: Option<UserListItemOutput>,
}
