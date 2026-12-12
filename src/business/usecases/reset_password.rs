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

#[cfg(test)]
mod tests {
    use super::{ResetPassword, ResetPasswordError, ResetPasswordInput};
    use crate::business::{
        EntityBuilder,
        entities::user::{
            UserBuilder,
            user_gateway::{InMemoryUserGateway, UserGateway},
        },
        services::password_encoder::PasswordEncoderDouble,
    };
    use jsonrpc_usecase::UseCaseExecutionError;
    use serde_json::json;
    use std::{error::Error, io, sync::Arc};

    #[tokio::test]
    async fn returns_user_not_found_when_reset_password_code_does_not_exist()
    -> Result<(), Box<dyn Error>> {
        let password_encoder = Arc::new(PasswordEncoderDouble::encoding("encoded-password"));
        let use_case = ResetPassword {
            user_gateway: Arc::new(InMemoryUserGateway::default()),
            password_encoder: password_encoder.clone(),
        };

        let result = use_case
            .execute(reset_password_input("unknown-code", "new-password")?)
            .await;

        assert!(matches!(
            result,
            Err(UseCaseExecutionError::Execution(
                ResetPasswordError::UserNotFound(_)
            ))
        ));
        assert!(password_encoder.received_password().is_none());
        Ok(())
    }

    #[tokio::test]
    async fn encodes_password_and_saves_user_found_by_reset_password_code()
    -> Result<(), Box<dyn Error>> {
        let user_gateway = Arc::new(InMemoryUserGateway::default());
        let mut user = UserBuilder::init()
            .with_username("alice".to_owned())
            .with_email("alice@example.com".to_owned())
            .with_password("old-encoded-password".to_owned())
            .build();
        user.define_reset_password_code("reset-password-code".to_owned());
        user_gateway.save(&user).await?;
        let password_encoder = Arc::new(PasswordEncoderDouble::encoding("new-encoded-password"));
        let use_case = ResetPassword {
            user_gateway: user_gateway.clone(),
            password_encoder: password_encoder.clone(),
        };

        let output = use_case
            .execute(reset_password_input("reset-password-code", "new-password")?)
            .await?;

        let saved_user = user_gateway
            .find_one_by_email_or_username("alice@example.com", "alice")
            .await?
            .ok_or_else(|| io::Error::other("user should still exist"))?;
        assert_eq!(
            password_encoder.received_password().as_deref(),
            Some("new-password")
        );
        assert_eq!(saved_user.password(), "new-encoded-password");
        assert_eq!(saved_user.reset_password_code(), None);
        assert_eq!(output.id, saved_user.id().to_string());
        assert_eq!(output.username, "alice");
        assert_eq!(output.email, "alice@example.com");
        Ok(())
    }

    fn reset_password_input(
        code: &str,
        password: &str,
    ) -> Result<ResetPasswordInput, serde_json::Error> {
        serde_json::from_value(json!({
            "code": code,
            "password": password,
        }))
    }
}
