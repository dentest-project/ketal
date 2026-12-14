use crate::business::entities::assistant_scope::AssistantScope;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AccessTokenOutput {
    pub id: String,
    pub name: String,
    pub scopes: Vec<AssistantScope>,
    pub created_at: String,
    pub expires_at: Option<String>,
    pub last_used_at: Option<String>,
}
