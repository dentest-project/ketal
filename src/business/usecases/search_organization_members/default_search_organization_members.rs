use super::SearchOrganizationMembers;
use crate::wiring;

impl Default for SearchOrganizationMembers {
    fn default() -> Self {
        Self {
            user_gateway: wiring::user_gateway(),
            organization_gateway: wiring::organization_gateway(),
            organization_user_gateway: wiring::organization_user_gateway(),
        }
    }
}
