use super::ListMyAccessTokens;
use crate::wiring;

impl Default for ListMyAccessTokens {
    fn default() -> Self {
        Self {
            access_token_gateway: wiring::access_token_gateway(),
        }
    }
}
