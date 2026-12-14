use super::RewriteStep;
use crate::wiring;

impl Default for RewriteStep {
    fn default() -> Self {
        Self {
            organization_user_gateway: wiring::organization_user_gateway(),
            project_gateway: wiring::project_gateway(),
            project_user_gateway: wiring::project_user_gateway(),
            tag_gateway: wiring::tag_gateway(),
            step_gateway: wiring::step_gateway(),
            domain_entity_gateway: wiring::domain_entity_gateway(),
            feature_gateway: wiring::feature_gateway(),
        }
    }
}
