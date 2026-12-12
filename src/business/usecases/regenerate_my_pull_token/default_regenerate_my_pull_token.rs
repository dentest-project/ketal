use super::RegenerateMyPullToken;
use crate::wiring;

impl Default for RegenerateMyPullToken {
    fn default() -> Self {
        Self {
            project_gateway: wiring::project_gateway(),
            project_user_gateway: wiring::project_user_gateway(),
            pull_token_generator: wiring::pull_token_generator(),
        }
    }
}
