mod default_send_reset_password_request_email;

use crate::{
    business::{
        entities::user::user_gateway::{UserGateway, UserGatewayError},
        error::{GatewayError, UnexpectedError, UserNotFoundError},
        usecases::{
            outputs::user::ResetPasswordRequestRecipient,
            request_password_reset::RequestPasswordResetInput,
        },
    },
    infrastructure::{
        communication::email::{ResetPasswordRequestMail, Sender, SenderError},
        transaction::run_in_transaction,
    },
};
use jsonrpc_usecase::{UseCaseEvent, UseCaseEventConsumer};
use std::sync::Arc;
use thiserror::Error;

pub struct SendResetPasswordRequestEmail {
    user_gateway: Arc<dyn UserGateway>,
    sender: Arc<dyn Sender>,
    allowed_origin: String,
}

impl SendResetPasswordRequestEmail {
    pub fn new(
        user_gateway: Arc<dyn UserGateway>,
        sender: Arc<dyn Sender>,
        allowed_origin: String,
    ) -> Self {
        Self {
            user_gateway,
            sender,
            allowed_origin,
        }
    }

    async fn send_reset_password_request_email(
        &self,
        subject: &str,
    ) -> Result<(), SendResetPasswordRequestEmailError> {
        let recipient = self.retrieve_recipient(subject).await?;
        let reset_password_code = recipient
            .reset_password_code
            .ok_or(SendResetPasswordRequestEmailError::MissingResetPasswordCode)?;
        let mail = ResetPasswordRequestMail::new(reset_password_link(
            &self.allowed_origin,
            &reset_password_code,
        ));

        self.sender.send(&mail, recipient.email).await?;

        Ok(())
    }

    async fn retrieve_recipient(
        &self,
        subject: &str,
    ) -> Result<ResetPasswordRequestRecipient, SendResetPasswordRequestEmailError> {
        run_in_transaction(async {
            let user = self
                .user_gateway
                .find_one_by_email_or_username(subject, subject)
                .await?
                .ok_or(UserNotFoundError)?;

            Ok(ResetPasswordRequestRecipient::from(&user))
        })
        .await
    }
}

#[derive(Debug, Error)]
enum SendResetPasswordRequestEmailError {
    #[error(transparent)]
    UserNotFound(#[from] UserNotFoundError),
    #[error("reset password code is missing")]
    MissingResetPasswordCode,
    #[error(transparent)]
    Gateway(#[from] GatewayError),
    #[error(transparent)]
    Unexpected(#[from] UnexpectedError),
    #[error(transparent)]
    Sender(#[from] SenderError),
}

impl From<UserGatewayError> for SendResetPasswordRequestEmailError {
    fn from(error: UserGatewayError) -> Self {
        match error {
            UserGatewayError::Gateway(error) => error.into(),
            UserGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[UseCaseEventConsumer(event = "DidRequestPasswordReset")]
impl SendResetPasswordRequestEmail {
    async fn consume(&self, event: &UseCaseEvent) {
        let Some(input) = event.get_input::<RequestPasswordResetInput>() else {
            eprintln!("DidRequestPasswordReset event input is missing or has an unexpected type");
            return;
        };

        if let Err(error) = self.send_reset_password_request_email(&input.subject).await {
            eprintln!("failed to send reset password request email: {error}");
        }
    }
}

fn reset_password_link(allowed_origin: &str, reset_password_code: &str) -> String {
    format!(
        "{}/reset-password?code={reset_password_code}",
        allowed_origin.trim_end_matches('/')
    )
}
