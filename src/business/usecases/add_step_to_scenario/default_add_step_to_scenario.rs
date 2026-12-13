use super::AddStepToScenario;
use crate::wiring;

impl Default for AddStepToScenario {
    fn default() -> Self {
        Self {
            organization_user_gateway: wiring::organization_user_gateway(),
            project_gateway: wiring::project_gateway(),
            project_user_gateway: wiring::project_user_gateway(),
            feature_gateway: wiring::feature_gateway(),
            step_gateway: wiring::step_gateway(),
            fake_data_generator: wiring::fake_data_generator(),
        }
    }
}
