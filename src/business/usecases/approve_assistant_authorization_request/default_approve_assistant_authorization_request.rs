use super::ApproveAssistantAuthorizationRequest;
use crate::wiring;

impl Default for ApproveAssistantAuthorizationRequest {
    fn default() -> Self {
        Self {
            assistant_authorization_request_gateway:
                wiring::assistant_authorization_request_gateway(),
            assistant_authorization_code_gateway: wiring::assistant_authorization_code_gateway(),
            secret_generator: wiring::secret_generator(),
            authorization_server: wiring::authorization_server(),
        }
    }
}
