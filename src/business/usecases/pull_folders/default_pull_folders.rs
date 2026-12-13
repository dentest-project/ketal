use super::PullFolders;
use crate::wiring;

impl Default for PullFolders {
    fn default() -> Self {
        Self {
            project_user_gateway: wiring::project_user_gateway(),
            path_gateway: wiring::path_gateway(),
        }
    }
}
