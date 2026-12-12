use super::UpdateMyPersonalInformation;
use crate::wiring;

impl Default for UpdateMyPersonalInformation {
    fn default() -> Self {
        Self {
            user_gateway: wiring::user_gateway(),
            password_encoder: wiring::password_encoder(),
        }
    }
}
