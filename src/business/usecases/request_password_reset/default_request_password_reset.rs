use super::RequestPasswordReset;
use crate::wiring;

impl Default for RequestPasswordReset {
    fn default() -> Self {
        Self {
            user_gateway: wiring::user_gateway(),
            reset_password_code_generator: wiring::reset_password_code_generator(),
        }
    }
}
