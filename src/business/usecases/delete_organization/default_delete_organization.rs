use super::DeleteOrganization;
use crate::wiring;

impl Default for DeleteOrganization {
    fn default() -> Self {
        Self {
            organization_gateway: wiring::organization_gateway(),
            organization_user_gateway: wiring::organization_user_gateway(),
        }
    }
}
