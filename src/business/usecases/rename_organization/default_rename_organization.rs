use super::RenameOrganization;
use crate::wiring;

impl Default for RenameOrganization {
    fn default() -> Self {
        Self {
            organization_gateway: wiring::organization_gateway(),
            organization_user_gateway: wiring::organization_user_gateway(),
        }
    }
}
