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

#[cfg(test)]
mod tests {
    use super::request_password_reset_input::RequestPasswordResetInput;
    use super::{RequestPasswordReset, RequestPasswordResetError};
    use crate::business::{
        EntityBuilder,
        entities::user::{
            User, UserBuilder,
            user_gateway::{InMemoryUserGateway, UserGateway},
        },
        error::ResetPasswordRequestTooEarlyError,
        services::reset_password_code_generator::ResetPasswordCodeGeneratorDouble,
    };
    use jsonrpc_usecase::UseCaseExecutionError;
    use serde_json::json;
    use std::{error::Error, io, sync::Arc};

    #[tokio::test]
    async fn returns_user_not_found_when_user_does_not_exist() -> Result<(), Box<dyn Error>> {
        let reset_password_code_generator = Arc::new(ResetPasswordCodeGeneratorDouble::generating(
            "reset-password-code",
        ));
        let use_case = RequestPasswordReset {
            user_gateway: Arc::new(InMemoryUserGateway::default()),
            reset_password_code_generator: reset_password_code_generator.clone(),
        };

        let result = use_case
            .execute(request_password_reset_input("alice")?)
            .await;

        assert!(matches!(
            result,
            Err(UseCaseExecutionError::Execution(
                RequestPasswordResetError::UserNotFound(_)
            ))
        ));
        assert_eq!(reset_password_code_generator.calls(), 0);
        Ok(())
    }

    #[tokio::test]
    async fn returns_too_early_when_latest_request_is_less_than_two_hours_old()
    -> Result<(), Box<dyn Error>> {
        let user_gateway = Arc::new(InMemoryUserGateway::default());
        let mut user = alice();
        user.define_reset_password_code("existing-reset-password-code".to_owned());
        user_gateway.save(&user).await?;
        let reset_password_code_generator = Arc::new(ResetPasswordCodeGeneratorDouble::generating(
            "reset-password-code",
        ));
        let use_case = RequestPasswordReset {
            user_gateway: user_gateway.clone(),
            reset_password_code_generator: reset_password_code_generator.clone(),
        };

        let result = use_case
            .execute(request_password_reset_input("alice")?)
            .await;

        assert!(matches!(
            result,
            Err(UseCaseExecutionError::Execution(
                RequestPasswordResetError::ResetPasswordRequestTooEarly(error)
            )) if error == ResetPasswordRequestTooEarlyError::new(120)
        ));
        assert_eq!(reset_password_code_generator.calls(), 0);
        assert_eq!(
            user_gateway
                .find_one_by_email_or_username("alice@example.com", "alice")
                .await?,
            Some(user)
        );
        Ok(())
    }

    #[tokio::test]
    async fn generates_reset_password_code_saves_user_and_returns_unit()
    -> Result<(), Box<dyn Error>> {
        let user_gateway = Arc::new(InMemoryUserGateway::default());
        user_gateway.save(&alice()).await?;
        let reset_password_code_generator = Arc::new(ResetPasswordCodeGeneratorDouble::generating(
            "reset-password-code",
        ));
        let use_case = RequestPasswordReset {
            user_gateway: user_gateway.clone(),
            reset_password_code_generator: reset_password_code_generator.clone(),
        };

        use_case
            .execute(request_password_reset_input("ALICE@EXAMPLE.COM")?)
            .await?;

        let saved_user = user_gateway
            .find_one_by_email_or_username("alice@example.com", "alice")
            .await?
            .ok_or_else(|| io::Error::other("user should still exist"))?;
        assert_eq!(reset_password_code_generator.calls(), 1);
        assert_eq!(
            saved_user.reset_password_code(),
            Some("reset-password-code")
        );
        assert!(saved_user.ensure_can_request_password_reset().is_err());
        Ok(())
    }

    fn alice() -> User {
        UserBuilder::init()
            .with_username("alice".to_owned())
            .with_email("alice@example.com".to_owned())
            .with_password("hashed-password".to_owned())
            .build()
    }

    fn request_password_reset_input(
        subject: &str,
    ) -> Result<RequestPasswordResetInput, serde_json::Error> {
        serde_json::from_value(json!({
            "subject": subject,
        }))
    }
}
