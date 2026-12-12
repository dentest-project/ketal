use super::AddUserToOrganization;
use crate::wiring;

impl Default for AddUserToOrganization {
    fn default() -> Self {
        Self {
            organization_gateway: wiring::organization_gateway(),
            organization_user_gateway: wiring::organization_user_gateway(),
            user_gateway: wiring::user_gateway(),
        }
    }
}
