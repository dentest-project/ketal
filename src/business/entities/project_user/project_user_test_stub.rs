use super::ProjectUser;
use crate::business::entities::user::User;

impl ProjectUser {
    pub(crate) fn user(&self) -> &User {
        &self.user
    }
}
