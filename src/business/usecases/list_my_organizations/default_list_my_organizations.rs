use super::ListMyOrganizations;
use crate::wiring;

impl Default for ListMyOrganizations {
    fn default() -> Self {
        Self {
            organization_user_gateway: wiring::organization_user_gateway(),
        }
    }
}
