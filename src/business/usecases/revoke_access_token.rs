mod default_revoke_access_token;
mod revoke_access_token_input;

use crate::{
    business::{
        RequestContext,
        entities::{
            access_token::{
                AccessToken,
                access_token_gateway::{AccessTokenGateway, AccessTokenGatewayError},
            },
            user::User,
        },
        error::{AccessTokenNotFoundError, GatewayError, UnexpectedError, use_case_error},
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use revoke_access_token_input::RevokeAccessTokenInput;

pub struct RevokeAccessToken {
    access_token_gateway: Arc<dyn AccessTokenGateway>,
}

use_case_error! {
    pub enum RevokeAccessTokenError {
        AccessTokenNotFound(AccessTokenNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<AccessTokenGatewayError> for RevokeAccessTokenError {
    fn from(error: AccessTokenGatewayError) -> Self {
        match error {
            AccessTokenGatewayError::Gateway(error) => error.into(),
            AccessTokenGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl RevokeAccessToken {
    async fn execute(&self, input: RevokeAccessTokenInput) -> Result<(), RevokeAccessTokenError> {
        let user = self.authenticated_user()?;
        let access_token = self.retrieve_access_token(input.access_token_id).await?;
        access_token.ensure_belongs_to(&user)?;
        self.delete_access_token(&access_token).await
    }

    fn authenticated_user(&self) -> Result<User, RevokeAccessTokenError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_access_token(
        &self,
        access_token_id: Uuid,
    ) -> Result<AccessToken, RevokeAccessTokenError> {
        self.access_token_gateway
            .find_one_by_id(access_token_id)
            .await?
            .ok_or_else(|| AccessTokenNotFoundError.into())
    }

    async fn delete_access_token(
        &self,
        access_token: &AccessToken,
    ) -> Result<(), RevokeAccessTokenError> {
        Ok(self.access_token_gateway.delete(access_token).await?)
    }
}
