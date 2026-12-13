use super::PullFeatures;
use crate::wiring;

impl Default for PullFeatures {
    fn default() -> Self {
        Self {
            project_user_gateway: wiring::project_user_gateway(),
            feature_gateway: wiring::feature_gateway(),
        }
    }
}
