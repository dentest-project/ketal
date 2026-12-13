use super::DenyAssistantAuthorizationRequest;
use crate::wiring;

impl Default for DenyAssistantAuthorizationRequest {
    fn default() -> Self {
        Self {
            assistant_authorization_request_gateway:
                wiring::assistant_authorization_request_gateway(),
            authorization_server: wiring::authorization_server(),
        }
    }
}
