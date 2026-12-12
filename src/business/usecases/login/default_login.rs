use super::Login;
use crate::wiring;

impl Default for Login {
    fn default() -> Self {
        Self {
            user_gateway: wiring::user_gateway(),
            password_decoder: wiring::password_decoder(),
            token_generator: wiring::token_generator(),
        }
    }
}
