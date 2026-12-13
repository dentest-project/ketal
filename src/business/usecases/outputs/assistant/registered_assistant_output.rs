use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RegisteredAssistantOutput {
    pub client_id: String,
    pub client_name: String,
    pub redirect_uris: Vec<String>,
}
