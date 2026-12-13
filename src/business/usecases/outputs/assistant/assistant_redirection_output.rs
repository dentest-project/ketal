use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AssistantRedirectionOutput {
    pub redirect_uri: String,
}
