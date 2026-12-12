mod default_request_password_reset;
mod request_password_reset_input;

use crate::business::{
    entities::user::{
        User,
        user_gateway::{UserGateway, UserGatewayError},
    },
    error::{
        GatewayError, ResetPasswordRequestTooEarlyError, UnexpectedError, UserNotFoundError,
        use_case_error,
    },
    services::ResetPasswordCodeGenerator,
};
use jsonrpc_usecase::UseCase;
use macros::Transactional;
use std::sync::Arc;

pub use request_password_reset_input::RequestPasswordResetInput;

pub struct RequestPasswordReset {
    user_gateway: Arc<dyn UserGateway>,
    reset_password_code_generator: Arc<dyn ResetPasswordCodeGenerator>,
}

use_case_error! {
    pub enum RequestPasswordResetError {
        UserNotFound(UserNotFoundError),
        ResetPasswordRequestTooEarly(ResetPasswordRequestTooEarlyError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<UserGatewayError> for RequestPasswordResetError {
    fn from(error: UserGatewayError) -> Self {
        match error {
            UserGatewayError::Gateway(error) => error.into(),
            UserGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase]
impl RequestPasswordReset {
    async fn execute(
        &self,
        input: RequestPasswordResetInput,
    ) -> Result<(), RequestPasswordResetError> {
        let mut user = self.retrieve_user(&input.subject).await?;
        user.ensure_can_request_password_reset()?;
        self.define_reset_password_code(&mut user).await?;

        Ok(())
    }

    async fn retrieve_user(&self, subject: &str) -> Result<User, RequestPasswordResetError> {
        self.user_gateway
            .find_one_by_email_or_username(subject, subject)
            .await?
            .ok_or_else(|| UserNotFoundError.into())
    }

    async fn define_reset_password_code(
        &self,
        user: &mut User,
    ) -> Result<(), RequestPasswordResetError> {
        user.define_reset_password_code(self.reset_password_code_generator.generate());
        self.user_gateway.save(user).await?;

        Ok(())
    }
}
