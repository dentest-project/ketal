use super::RefreshAssistantTokens;
use crate::wiring;

impl Default for RefreshAssistantTokens {
    fn default() -> Self {
        Self {
            assistant_connection_gateway: wiring::assistant_connection_gateway(),
            secret_generator: wiring::secret_generator(),
            assistant_access_tokens: wiring::assistant_access_tokens(),
            authorization_server: wiring::authorization_server(),
        }
    }
}
