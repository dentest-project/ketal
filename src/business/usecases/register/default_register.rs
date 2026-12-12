use super::Register;
use crate::wiring;

impl Default for Register {
    fn default() -> Self {
        Self {
            user_gateway: wiring::user_gateway(),
            password_encoder: wiring::password_encoder(),
        }
    }
}
