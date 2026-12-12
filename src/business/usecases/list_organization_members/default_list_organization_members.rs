use super::ListOrganizationMembers;
use crate::wiring;

impl Default for ListOrganizationMembers {
    fn default() -> Self {
        Self {
            organization_gateway: wiring::organization_gateway(),
            organization_user_gateway: wiring::organization_user_gateway(),
        }
    }
}
