use super::ListMyAssistants;
use crate::wiring;

impl Default for ListMyAssistants {
    fn default() -> Self {
        Self {
            assistant_connection_gateway: wiring::assistant_connection_gateway(),
        }
    }
}
