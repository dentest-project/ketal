use super::User;
use crate::business::{
    services::token_generator::TokenSubject,
    usecases::outputs::user::{
        ResetPasswordRequestRecipient, UserDetailedOutput, UserListItemOutput,
    },
};

impl From<&User> for UserDetailedOutput {
    fn from(user: &User) -> Self {
        Self {
            id: user.id.to_string(),
            username: user.username.clone(),
            email: user.email.clone(),
        }
    }
}

impl From<&User> for UserListItemOutput {
    fn from(user: &User) -> Self {
        Self {
            id: user.id.to_string(),
            username: user.username.clone(),
        }
    }
}

impl From<&User> for TokenSubject {
    fn from(user: &User) -> Self {
        Self {
            username: user.username.clone(),
        }
    }
}

impl From<&User> for ResetPasswordRequestRecipient {
    fn from(user: &User) -> Self {
        Self {
            email: user.email.clone(),
            reset_password_code: user.reset_password_code.clone(),
        }
    }
}
