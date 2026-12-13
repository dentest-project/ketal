use super::AssistantAuthorizationRequest;
use crate::business::usecases::outputs::assistant::AssistantAuthorizationRequestOutput;
use url::Url;

impl From<&AssistantAuthorizationRequest> for AssistantAuthorizationRequestOutput {
    fn from(request: &AssistantAuthorizationRequest) -> Self {
        Self {
            id: request.id.to_string(),
            assistant_id: request.assistant_id.clone(),
            assistant_name: request.assistant_name.clone(),
            redirect_host: Url::parse(&request.redirect_uri)
                .ok()
                .and_then(|uri| uri.host_str().map(str::to_owned))
                .unwrap_or_default(),
            scopes: request.scopes.clone(),
        }
    }
}
