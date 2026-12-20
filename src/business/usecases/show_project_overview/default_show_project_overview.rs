use super::ShowProjectOverview;
use crate::wiring;

impl Default for ShowProjectOverview {
    fn default() -> Self {
        Self {
            organization_user_gateway: wiring::organization_user_gateway(),
            project_gateway: wiring::project_gateway(),
            project_user_gateway: wiring::project_user_gateway(),
            domain_entity_gateway: wiring::domain_entity_gateway(),
            domain_fixture_gateway: wiring::domain_fixture_gateway(),
            feature_gateway: wiring::feature_gateway(),
            step_gateway: wiring::step_gateway(),
        }
    }
}
