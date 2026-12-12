use super::ChangeProjectVisibility;
use crate::wiring;

impl Default for ChangeProjectVisibility {
    fn default() -> Self {
        Self {
            organization_user_gateway: wiring::organization_user_gateway(),
            project_gateway: wiring::project_gateway(),
            project_user_gateway: wiring::project_user_gateway(),
        }
    }
}
