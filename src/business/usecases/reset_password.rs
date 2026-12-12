mod default_reset_password;
mod reset_password_input;

use crate::business::{
    entities::user::{
        User,
        user_gateway::{UserGateway, UserGatewayError},
    },
    error::{
        GatewayError, PasswordEncoderError, UnexpectedError, UserNotFoundError, use_case_error,
    },
    services::PasswordEncoder,
    usecases::outputs::user::UserDetailedOutput,
};
use jsonrpc_usecase::UseCase;
use macros::Transactional;
use std::sync::Arc;

pub use reset_password_input::ResetPasswordInput;

pub struct ResetPassword {
    user_gateway: Arc<dyn UserGateway>,
    password_encoder: Arc<dyn PasswordEncoder>,
}

use_case_error! {
    pub enum ResetPasswordError {
        UserNotFound(UserNotFoundError),
        Gateway(GatewayError),
        PasswordEncoder(PasswordEncoderError),
        Unexpected(UnexpectedError),
    }
}

impl From<UserGatewayError> for ResetPasswordError {
    fn from(error: UserGatewayError) -> Self {
        match error {
            UserGatewayError::Gateway(error) => error.into(),
            UserGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase]
impl ResetPassword {
    async fn execute(
        &self,
        input: ResetPasswordInput,
    ) -> Result<UserDetailedOutput, ResetPasswordError> {
        let mut user = self
            .retrieve_user_by_reset_password_code(&input.code)
            .await?;
        let encoded_password = self.encode_password(&input.password)?;
        self.reset_password(&mut user, encoded_password).await?;

        Ok((&user).into())
    }

    async fn retrieve_user_by_reset_password_code(
        &self,
        code: &str,
    ) -> Result<User, ResetPasswordError> {
        self.user_gateway
            .find_one_by_reset_password_code(code)
            .await?
            .ok_or_else(|| UserNotFoundError.into())
    }

    fn encode_password(&self, password: &str) -> Result<String, ResetPasswordError> {
        Ok(self.password_encoder.encode(password)?)
    }

    async fn reset_password(
        &self,
        user: &mut User,
        encoded_password: String,
    ) -> Result<(), ResetPasswordError> {
        user.reset_password(encoded_password);
        self.user_gateway.save(user).await?;

        Ok(())
    }
}
