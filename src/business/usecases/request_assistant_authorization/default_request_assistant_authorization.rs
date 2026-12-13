use super::RequestAssistantAuthorization;
use crate::wiring;

impl Default for RequestAssistantAuthorization {
    fn default() -> Self {
        Self {
            assistant_gateway: wiring::assistant_gateway(),
            assistant_authorization_request_gateway:
                wiring::assistant_authorization_request_gateway(),
            assistant_metadata_documents: wiring::assistant_metadata_documents(),
            authorization_server: wiring::authorization_server(),
        }
    }
}
