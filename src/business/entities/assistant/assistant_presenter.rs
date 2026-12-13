use super::Assistant;
use crate::business::usecases::outputs::assistant::RegisteredAssistantOutput;

impl From<&Assistant> for RegisteredAssistantOutput {
    fn from(assistant: &Assistant) -> Self {
        Self {
            client_id: assistant.id.clone(),
            client_name: assistant.name.clone(),
            redirect_uris: assistant.redirect_uris.clone(),
        }
    }
}
