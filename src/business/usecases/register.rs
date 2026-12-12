mod default_register;
mod register_input;

use crate::business::{
    EntityBuilder,
    entities::user::{
        User, UserBuilder,
        user_gateway::{UserGateway, UserGatewayError},
    },
    error::{
        GatewayError, PasswordEncoderError, UnexpectedError, UserAlreadyExistsError, use_case_error,
    },
    services::PasswordEncoder,
    usecases::outputs::user::UserDetailedOutput,
};
use jsonrpc_usecase::UseCase;
use macros::Transactional;
use std::sync::Arc;

pub use register_input::RegisterInput;

pub struct Register {
    user_gateway: Arc<dyn UserGateway>,
    password_encoder: Arc<dyn PasswordEncoder>,
}

use_case_error! {
    pub enum RegisterError {
        UserAlreadyExists(UserAlreadyExistsError),
        Gateway(GatewayError),
        PasswordEncoder(PasswordEncoderError),
        Unexpected(UnexpectedError),
    }
}

impl From<UserGatewayError> for RegisterError {
    fn from(error: UserGatewayError) -> Self {
        match error {
            UserGatewayError::Gateway(error) => error.into(),
            UserGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase]
impl Register {
    async fn execute(&self, input: RegisterInput) -> Result<UserDetailedOutput, RegisterError> {
        self.ensure_username_and_email_are_not_used(&input.username, &input.email)
            .await?;
        let encoded_password = self.encode_password(&input.password)?;
        let user = self
            .create_user(input.username, input.email, encoded_password)
            .await?;

        Ok((&user).into())
    }

    async fn ensure_username_and_email_are_not_used(
        &self,
        username: &str,
        email: &str,
    ) -> Result<(), RegisterError> {
        if self
            .user_gateway
            .find_one_by_email_or_username(email, username)
            .await?
            .is_some()
        {
            return Err(UserAlreadyExistsError.into());
        }

        Ok(())
    }

    fn encode_password(&self, password: &str) -> Result<String, RegisterError> {
        Ok(self.password_encoder.encode(password)?)
    }

    async fn create_user(
        &self,
        username: String,
        email: String,
        encoded_password: String,
    ) -> Result<User, RegisterError> {
        let user = UserBuilder::init()
            .with_username(username)
            .with_email(email)
            .with_password(encoded_password)
            .build();
        self.user_gateway.save(&user).await?;

        Ok(user)
    }
}

#[cfg(test)]
mod tests {
    use super::register_input::RegisterInput;
    use super::{Register, RegisterError};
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
    async fn returns_user_already_exists_when_email_or_username_is_taken()
    -> Result<(), Box<dyn Error>> {
        let user_gateway = Arc::new(InMemoryUserGateway::default());
        let existing_user = UserBuilder::init()
            .with_username("Alice".to_owned())
            .with_email("Alice@Example.com".to_owned())
            .with_password("hashed-password".to_owned())
            .build();
        let password_encoder = Arc::new(PasswordEncoderDouble::encoding("hashed-password"));
        let register = Register {
            user_gateway: user_gateway.clone(),
            password_encoder: password_encoder.clone(),
        };
        let input: RegisterInput = serde_json::from_value(json!({
            "username": "alice",
            "email": "alice@example.com",
            "password": "secret123"
        }))?;
        user_gateway.save(&existing_user).await?;

        let result = register.execute(input).await;

        assert!(matches!(
            result,
            Err(UseCaseExecutionError::Execution(
                RegisterError::UserAlreadyExists(_)
            ))
        ));
        assert!(password_encoder.received_password().is_none());
        Ok(())
    }

    #[tokio::test]
    async fn hashes_password_saves_user_and_returns_detailed_output() -> Result<(), Box<dyn Error>>
    {
        let user_gateway = Arc::new(InMemoryUserGateway::default());
        let password_encoder = Arc::new(PasswordEncoderDouble::encoding("hashed-password"));
        let register = Register {
            user_gateway: user_gateway.clone(),
            password_encoder: password_encoder.clone(),
        };
        let input: RegisterInput = serde_json::from_value(json!({
            "username": "  alice  ",
            "email": "  alice@example.com  ",
            "password": "  secret123  "
        }))?;

        let output = register.execute(input).await?;
        let saved_user = user_gateway
            .find_one_by_email_or_username("alice@example.com", "alice")
            .await?
            .ok_or_else(|| io::Error::other("registered user should be saved"))?;

        assert_eq!(
            password_encoder.received_password().as_deref(),
            Some("secret123")
        );
        assert_eq!(saved_user.username(), "alice");
        assert_eq!(saved_user.email(), "alice@example.com");
        assert_eq!(saved_user.password(), "hashed-password");
        assert_eq!(output.id, saved_user.id().to_string());
        assert_eq!(output.username, "alice");
        assert_eq!(output.email, "alice@example.com");
        Ok(())
    }
}
