use super::ExchangeAssistantAuthorizationCode;
use crate::wiring;

impl Default for ExchangeAssistantAuthorizationCode {
    fn default() -> Self {
        Self {
            assistant_authorization_code_gateway: wiring::assistant_authorization_code_gateway(),
            assistant_connection_gateway: wiring::assistant_connection_gateway(),
            secret_generator: wiring::secret_generator(),
            assistant_access_tokens: wiring::assistant_access_tokens(),
            authorization_server: wiring::authorization_server(),
        }
    }
}
