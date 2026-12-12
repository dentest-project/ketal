mod default_send_reset_password_email;

use crate::{
    business::usecases::outputs::user::UserDetailedOutput,
    infrastructure::communication::email::{ResetPasswordMail, Sender, SenderError},
};
use jsonrpc_usecase::{UseCaseEvent, UseCaseEventConsumer};
use std::sync::Arc;

pub struct SendResetPasswordEmail {
    sender: Arc<dyn Sender>,
}

impl SendResetPasswordEmail {
    pub fn new(sender: Arc<dyn Sender>) -> Self {
        Self { sender }
    }

    async fn send_reset_password_email(
        &self,
        user: &UserDetailedOutput,
    ) -> Result<(), SenderError> {
        let mail = ResetPasswordMail::new();

        self.sender.send(&mail, user.email.clone()).await
    }
}

#[UseCaseEventConsumer(event = "DidResetPassword")]
impl SendResetPasswordEmail {
    async fn consume(&self, event: &UseCaseEvent) {
        let Some(user) = event.get_output::<UserDetailedOutput>() else {
            eprintln!("DidResetPassword event output is missing or has an unexpected type");
            return;
        };

        if let Err(error) = self.send_reset_password_email(user).await {
            eprintln!("failed to send reset password email: {error}");
        }
    }
}
