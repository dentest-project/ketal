mod default_list_my_access_tokens;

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
        error::{GatewayError, UnexpectedError, use_case_error},
        usecases::outputs::access_token::AccessTokenListOutput,
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;

pub struct ListMyAccessTokens {
    access_token_gateway: Arc<dyn AccessTokenGateway>,
}

use_case_error! {
    pub enum ListMyAccessTokensError {
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<AccessTokenGatewayError> for ListMyAccessTokensError {
    fn from(error: AccessTokenGatewayError) -> Self {
        match error {
            AccessTokenGatewayError::Gateway(error) => error.into(),
            AccessTokenGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl ListMyAccessTokens {
    async fn execute(&self, _input: ()) -> Result<AccessTokenListOutput, ListMyAccessTokensError> {
        let user = self.authenticated_user()?;
        let access_tokens = self.retrieve_access_tokens(&user).await?;

        Ok(access_tokens.as_slice().into())
    }

    fn authenticated_user(&self) -> Result<User, ListMyAccessTokensError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_access_tokens(
        &self,
        user: &User,
    ) -> Result<Vec<AccessToken>, ListMyAccessTokensError> {
        Ok(self.access_token_gateway.find_by_user(user).await?)
    }
}
