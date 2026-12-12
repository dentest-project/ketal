use super::CloseMyAccount;
use crate::wiring;

impl Default for CloseMyAccount {
    fn default() -> Self {
        Self {
            user_gateway: wiring::user_gateway(),
            organization_gateway: wiring::organization_gateway(),
            organization_user_gateway: wiring::organization_user_gateway(),
            project_gateway: wiring::project_gateway(),
            project_user_gateway: wiring::project_user_gateway(),
        }
    }
}
