use super::ListMyProjects;
use crate::wiring;

impl Default for ListMyProjects {
    fn default() -> Self {
        Self {
            project_gateway: wiring::project_gateway(),
        }
    }
}
