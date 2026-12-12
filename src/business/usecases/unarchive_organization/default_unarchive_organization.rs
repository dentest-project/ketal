use super::UnarchiveOrganization;
use crate::wiring;

impl Default for UnarchiveOrganization {
    fn default() -> Self {
        Self {
            organization_gateway: wiring::organization_gateway(),
            organization_user_gateway: wiring::organization_user_gateway(),
        }
    }
}
