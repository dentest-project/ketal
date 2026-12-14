mod create_access_token_input;
mod default_create_access_token;

use crate::{
    business::{
        OwnedEntityBuilder, RequestContext,
        entities::{
            access_token::{
                AccessToken, AccessTokenBuilder,
                access_token_gateway::{AccessTokenGateway, AccessTokenGatewayError},
            },
            user::User,
        },
        error::{GatewayError, UnexpectedError, use_case_error},
        services::SecretGenerator,
        usecases::outputs::access_token::CreatedAccessTokenOutput,
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;

pub use create_access_token_input::CreateAccessTokenInput;

pub struct CreateAccessToken {
    access_token_gateway: Arc<dyn AccessTokenGateway>,
    secret_generator: Arc<dyn SecretGenerator>,
}

use_case_error! {
    pub enum CreateAccessTokenError {
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<AccessTokenGatewayError> for CreateAccessTokenError {
    fn from(error: AccessTokenGatewayError) -> Self {
        match error {
            AccessTokenGatewayError::Gateway(error) => error.into(),
            AccessTokenGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl CreateAccessToken {
    async fn execute(
        &self,
        input: CreateAccessTokenInput,
    ) -> Result<CreatedAccessTokenOutput, CreateAccessTokenError> {
        let user = self.authenticated_user()?;
        let secret = self.generate_secret();
        let access_token = self.create_access_token(&user, input, &secret).await?;

        Ok((&access_token, secret).into())
    }

    fn authenticated_user(&self) -> Result<User, CreateAccessTokenError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    fn generate_secret(&self) -> String {
        AccessToken::secret_ending_with(&self.secret_generator.generate())
    }

    async fn create_access_token(
        &self,
        user: &User,
        input: CreateAccessTokenInput,
        secret: &str,
    ) -> Result<AccessToken, CreateAccessTokenError> {
        let access_token = AccessTokenBuilder::within(user)
            .with_name(input.name)
            .with_scopes(input.scopes)
            .with_lifetime(input.lifetime)
            .with_secret(secret)
            .build();
        self.access_token_gateway.save(&access_token).await?;

        Ok(access_token)
    }
}
