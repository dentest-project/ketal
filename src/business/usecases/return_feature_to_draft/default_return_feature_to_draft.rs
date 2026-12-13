use super::ReturnFeatureToDraft;
use crate::wiring;

impl Default for ReturnFeatureToDraft {
    fn default() -> Self {
        Self {
            organization_user_gateway: wiring::organization_user_gateway(),
            project_gateway: wiring::project_gateway(),
            project_user_gateway: wiring::project_user_gateway(),
            feature_gateway: wiring::feature_gateway(),
        }
    }
}
