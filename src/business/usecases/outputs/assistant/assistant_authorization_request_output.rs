use crate::business::entities::assistant_scope::AssistantScope;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AssistantAuthorizationRequestOutput {
    pub id: String,
    pub assistant_id: String,
    pub assistant_name: String,
    pub redirect_host: String,
    pub scopes: Vec<AssistantScope>,
}
