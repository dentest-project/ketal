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

#[cfg(test)]
mod tests {
    use super::login_input::LoginInput;
    use super::{Login, LoginError};
    use crate::{
        business::{
            EntityBuilder,
            entities::user::{
                User, UserBuilder,
                user_gateway::{InMemoryUserGateway, UserGateway},
            },
            services::{
                password_decoder::PasswordDecoderDouble, token_generator::TokenGeneratorDouble,
            },
        },
        infrastructure::services::password_decoder::{
            Argon2PasswordDecoder, BcryptPasswordDecoder, MultiplePasswordDecoder,
        },
    };
    use jsonrpc_usecase::UseCaseExecutionError;
    use serde_json::json;
    use std::{error::Error, sync::Arc};

    const TEST_BCRYPT_COST: u32 = 4;

    #[tokio::test]
    async fn returns_invalid_credentials_when_user_does_not_exist() -> Result<(), Box<dyn Error>> {
        let user_gateway = Arc::new(InMemoryUserGateway::default());
        let password_decoder = Arc::new(PasswordDecoderDouble::matching(true));
        let token_generator = Arc::new(TokenGeneratorDouble::new("token"));
        let login = Login {
            user_gateway,
            password_decoder: password_decoder.clone(),
            token_generator: token_generator.clone(),
        };

        let result = login.execute(login_input("ALICE", "secret123")?).await;

        assert!(matches!(
            result,
            Err(UseCaseExecutionError::Execution(
                LoginError::InvalidCredentials(_)
            ))
        ));
        assert!(password_decoder.received_matches().is_empty());
        assert!(token_generator.received_usernames().is_empty());
        Ok(())
    }

    #[tokio::test]
    async fn returns_invalid_credentials_when_password_does_not_match() -> Result<(), Box<dyn Error>>
    {
        let user_gateway = Arc::new(InMemoryUserGateway::default());
        let user = saved_user(user_gateway.as_ref()).await?;
        let password_decoder = Arc::new(PasswordDecoderDouble::matching(false));
        let token_generator = Arc::new(TokenGeneratorDouble::new("token"));
        let login = Login {
            user_gateway,
            password_decoder: password_decoder.clone(),
            token_generator: token_generator.clone(),
        };

        let result = login.execute(login_input("alice", "secret123")?).await;

        assert!(matches!(
            result,
            Err(UseCaseExecutionError::Execution(
                LoginError::InvalidCredentials(_)
            ))
        ));
        assert_eq!(
            password_decoder.received_matches(),
            vec![("secret123".to_owned(), user.password().to_owned())]
        );
        assert!(token_generator.received_usernames().is_empty());
        Ok(())
    }

    #[tokio::test]
    async fn returns_token_when_credentials_match_with_username() -> Result<(), Box<dyn Error>> {
        let user_gateway = Arc::new(InMemoryUserGateway::default());
        saved_user(user_gateway.as_ref()).await?;
        let password_decoder = Arc::new(PasswordDecoderDouble::matching(true));
        let token_generator = Arc::new(TokenGeneratorDouble::new("generated-token"));
        let login = Login {
            user_gateway,
            password_decoder: password_decoder.clone(),
            token_generator: token_generator.clone(),
        };

        let output = login.execute(login_input("alice", "secret123")?).await?;

        assert_eq!(output.token, "generated-token");
        assert_eq!(
            token_generator.received_usernames(),
            vec!["alice".to_owned()]
        );
        Ok(())
    }

    #[tokio::test]
    async fn returns_token_when_credentials_match_with_email() -> Result<(), Box<dyn Error>> {
        let user_gateway = Arc::new(InMemoryUserGateway::default());
        saved_user(user_gateway.as_ref()).await?;
        let login = Login {
            user_gateway,
            password_decoder: Arc::new(PasswordDecoderDouble::matching(true)),
            token_generator: Arc::new(TokenGeneratorDouble::new("generated-token")),
        };

        let output = login
            .execute(login_input("ALICE@EXAMPLE.COM", "secret123")?)
            .await?;

        assert_eq!(output.token, "generated-token");
        Ok(())
    }

    #[tokio::test]
    async fn returns_token_when_bcrypt_password_matches() -> Result<(), Box<dyn Error>> {
        let user_gateway = Arc::new(InMemoryUserGateway::default());
        saved_user_with_password(
            user_gateway.as_ref(),
            bcrypt::hash("secret123", TEST_BCRYPT_COST)?,
        )
        .await?;
        let login = Login {
            user_gateway,
            password_decoder: Arc::new(MultiplePasswordDecoder::new(vec![
                Arc::new(Argon2PasswordDecoder::new()),
                Arc::new(BcryptPasswordDecoder::new()),
            ])),
            token_generator: Arc::new(TokenGeneratorDouble::new("generated-token")),
        };

        let output = login.execute(login_input("alice", "secret123")?).await?;

        assert_eq!(output.token, "generated-token");
        Ok(())
    }

    async fn saved_user(user_gateway: &dyn UserGateway) -> Result<User, Box<dyn Error>> {
        saved_user_with_password(user_gateway, "hashed-password".to_owned()).await
    }

    async fn saved_user_with_password(
        user_gateway: &dyn UserGateway,
        password: String,
    ) -> Result<User, Box<dyn Error>> {
        let user = UserBuilder::init()
            .with_username("alice".to_owned())
            .with_email("alice@example.com".to_owned())
            .with_password(password)
            .build();

        user_gateway.save(&user).await?;

        Ok(user)
    }

    fn login_input(subject: &str, password: &str) -> Result<LoginInput, serde_json::Error> {
        serde_json::from_value(json!({
            "subject": subject,
            "password": password
        }))
    }
}
