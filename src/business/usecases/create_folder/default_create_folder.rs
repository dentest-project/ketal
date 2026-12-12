use super::CreateFolder;
use crate::wiring;

impl Default for CreateFolder {
    fn default() -> Self {
        Self {
            organization_user_gateway: wiring::organization_user_gateway(),
            project_gateway: wiring::project_gateway(),
            project_user_gateway: wiring::project_user_gateway(),
            path_gateway: wiring::path_gateway(),
        }
    }
}
