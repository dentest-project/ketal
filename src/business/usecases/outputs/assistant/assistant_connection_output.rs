use crate::business::entities::assistant_scope::AssistantScope;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AssistantConnectionOutput {
    pub id: String,
    pub assistant_id: String,
    pub assistant_name: String,
    pub scopes: Vec<AssistantScope>,
    pub connected_at: String,
}
