use super::RevokeAccessToken;
use crate::wiring;

impl Default for RevokeAccessToken {
    fn default() -> Self {
        Self {
            access_token_gateway: wiring::access_token_gateway(),
        }
    }
}
