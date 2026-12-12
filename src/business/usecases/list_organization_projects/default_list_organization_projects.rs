use super::ListOrganizationProjects;
use crate::wiring;

impl Default for ListOrganizationProjects {
    fn default() -> Self {
        Self {
            organization_gateway: wiring::organization_gateway(),
            organization_user_gateway: wiring::organization_user_gateway(),
            project_gateway: wiring::project_gateway(),
            project_user_gateway: wiring::project_user_gateway(),
        }
    }
}
