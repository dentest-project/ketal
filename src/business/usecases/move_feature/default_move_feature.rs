use super::MoveFeature;
use crate::wiring;

impl Default for MoveFeature {
    fn default() -> Self {
        Self {
            organization_user_gateway: wiring::organization_user_gateway(),
            project_gateway: wiring::project_gateway(),
            project_user_gateway: wiring::project_user_gateway(),
            feature_gateway: wiring::feature_gateway(),
            path_gateway: wiring::path_gateway(),
        }
    }
}
