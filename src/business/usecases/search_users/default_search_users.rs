use super::SearchUsers;
use crate::wiring;

impl Default for SearchUsers {
    fn default() -> Self {
        Self {
            user_gateway: wiring::user_gateway(),
        }
    }
}
