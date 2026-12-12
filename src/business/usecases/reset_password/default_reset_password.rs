use super::ResetPassword;
use crate::wiring;

impl Default for ResetPassword {
    fn default() -> Self {
        Self {
            user_gateway: wiring::user_gateway(),
            password_encoder: wiring::password_encoder(),
        }
    }
}
