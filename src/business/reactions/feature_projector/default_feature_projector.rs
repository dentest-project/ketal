use super::FeatureProjector;
use crate::wiring;

impl Default for FeatureProjector {
    fn default() -> Self {
        Self {
            feature_gateway: wiring::feature_gateway(),
        }
    }
}
