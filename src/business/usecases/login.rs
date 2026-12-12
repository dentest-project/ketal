mod default_login;
mod login_input;
mod login_output;

use crate::business::{
    entities::user::{
        User,
        user_gateway::{UserGateway, UserGatewayError},
    },
    error::{
        GatewayError, InvalidCredentialsError, PasswordDecoderError, TokenGeneratorError,
        UnexpectedError, use_case_error,
    },
    services::{PasswordDecoder, TokenGenerator},
};
use jsonrpc_usecase::UseCase;
use macros::Transactional;
use std::sync::Arc;

pub use login_input::LoginInput;
pub use login_output::LoginOutput;

pub struct Login {
    user_gateway: Arc<dyn UserGateway>,
    password_decoder: Arc<dyn PasswordDecoder>,
    token_generator: Arc<dyn TokenGenerator>,
}

use_case_error! {
    pub enum LoginError {
        InvalidCredentials(InvalidCredentialsError),
        Gateway(GatewayError),
        PasswordDecoder(PasswordDecoderError),
        TokenGenerator(TokenGeneratorError),
        Unexpected(UnexpectedError),
    }
}

impl From<UserGatewayError> for LoginError {
    fn from(error: UserGatewayError) -> Self {
        match error {
            UserGatewayError::Gateway(error) => error.into(),
            UserGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase]
impl Login {
    async fn execute(&self, input: LoginInput) -> Result<LoginOutput, LoginError> {
        let user = self.retrieve_user(&input.subject).await?;
        self.ensure_password_matches(&user, &input.password)?;
        let token = self.generate_token(&user)?;

        Ok(LoginOutput { token })
    }

    async fn retrieve_user(&self, subject: &str) -> Result<User, LoginError> {
        self.user_gateway
            .find_one_by_email_or_username(subject, subject)
            .await?
            .ok_or_else(|| InvalidCredentialsError.into())
    }

    fn ensure_password_matches(&self, user: &User, password: &str) -> Result<(), LoginError> {
        if user.has_password(password, self.password_decoder.as_ref())? {
            Ok(())
        } else {
            Err(InvalidCredentialsError.into())
        }
    }

    fn generate_token(&self, user: &User) -> Result<String, LoginError> {
        Ok(self.token_generator.generate_for(user)?)
    }
}
