use super::RegisterAssistant;
use crate::wiring;

impl Default for RegisterAssistant {
    fn default() -> Self {
        Self {
            assistant_gateway: wiring::assistant_gateway(),
        }
    }
}
