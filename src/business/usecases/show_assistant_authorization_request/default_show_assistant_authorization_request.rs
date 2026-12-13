use super::ShowAssistantAuthorizationRequest;
use crate::wiring;

impl Default for ShowAssistantAuthorizationRequest {
    fn default() -> Self {
        Self {
            assistant_authorization_request_gateway:
                wiring::assistant_authorization_request_gateway(),
        }
    }
}
