use super::DisconnectAssistant;
use crate::wiring;

impl Default for DisconnectAssistant {
    fn default() -> Self {
        Self {
            assistant_connection_gateway: wiring::assistant_connection_gateway(),
        }
    }
}
