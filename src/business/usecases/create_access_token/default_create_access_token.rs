use super::CreateAccessToken;
use crate::wiring;

impl Default for CreateAccessToken {
    fn default() -> Self {
        Self {
            access_token_gateway: wiring::access_token_gateway(),
            secret_generator: wiring::secret_generator(),
        }
    }
}
