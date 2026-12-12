use super::RevealMyPullToken;
use crate::wiring;

impl Default for RevealMyPullToken {
    fn default() -> Self {
        Self {
            project_gateway: wiring::project_gateway(),
            project_user_gateway: wiring::project_user_gateway(),
            pull_token_generator: wiring::pull_token_generator(),
        }
    }
}
