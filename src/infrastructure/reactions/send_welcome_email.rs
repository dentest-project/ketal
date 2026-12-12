mod default_send_welcome_email;

use crate::{
    business::usecases::outputs::user::UserDetailedOutput,
    infrastructure::communication::email::{RegisterMail, Sender, SenderError},
};
use jsonrpc_usecase::{UseCaseEvent, UseCaseEventConsumer};
use std::sync::Arc;

pub struct SendWelcomeEmail {
    sender: Arc<dyn Sender>,
}

impl SendWelcomeEmail {
    pub fn new(sender: Arc<dyn Sender>) -> Self {
        Self { sender }
    }

    async fn send_welcome_email(&self, user: &UserDetailedOutput) -> Result<(), SenderError> {
        let mail = RegisterMail::new(user.username.clone());

        self.sender.send(&mail, user.email.clone()).await
    }
}

#[UseCaseEventConsumer(event = "DidRegister")]
impl SendWelcomeEmail {
    async fn consume(&self, event: &UseCaseEvent) {
        let Some(user) = event.get_output::<UserDetailedOutput>() else {
            eprintln!("DidRegister event output is missing or has an unexpected type");
            return;
        };

        if let Err(error) = self.send_welcome_email(user).await {
            eprintln!("failed to send welcome email: {error}");
        }
    }
}
