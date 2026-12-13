mod default_refresh_assistant_tokens;
mod refresh_assistant_tokens_input;

use crate::business::{
    entities::assistant_connection::{
        AssistantConnection,
        assistant_connection_gateway::{
            AssistantConnectionGateway, AssistantConnectionGatewayError,
        },
    },
    error::{
        GatewayError, GrantIssuedToAnotherAssistantError, RefreshTokenExpiredError,
        RefreshTokenNotFoundError, TokenGeneratorError, UnexpectedError, UnsupportedResourceError,
        use_case_error,
    },
    services::{
        AssistantAccessGrant, AssistantAccessToken, AssistantAccessTokens, AuthorizationServer,
        SecretGenerator,
    },
    usecases::outputs::assistant::AssistantTokensOutput,
};
use jsonrpc_usecase::UseCase;
use macros::Transactional;
use std::sync::Arc;

pub use refresh_assistant_tokens_input::RefreshAssistantTokensInput;

pub struct RefreshAssistantTokens {
    assistant_connection_gateway: Arc<dyn AssistantConnectionGateway>,
    secret_generator: Arc<dyn SecretGenerator>,
    assistant_access_tokens: Arc<dyn AssistantAccessTokens>,
    authorization_server: Arc<dyn AuthorizationServer>,
}

use_case_error! {
    pub enum RefreshAssistantTokensError {
        RefreshTokenNotFound(RefreshTokenNotFoundError),
        RefreshTokenExpired(RefreshTokenExpiredError),
        GrantIssuedToAnotherAssistant(GrantIssuedToAnotherAssistantError),
        UnsupportedResource(UnsupportedResourceError),
        TokenGenerator(TokenGeneratorError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<AssistantConnectionGatewayError> for RefreshAssistantTokensError {
    fn from(error: AssistantConnectionGatewayError) -> Self {
        match error {
            AssistantConnectionGatewayError::Gateway(error) => error.into(),
            AssistantConnectionGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase]
impl RefreshAssistantTokens {
    async fn execute(
        &self,
        input: RefreshAssistantTokensInput,
    ) -> Result<AssistantTokensOutput, RefreshAssistantTokensError> {
        let mut connection = self.retrieve_connection(&input.refresh_token).await?;
        connection.ensure_refreshable()?;
        connection.ensure_issued_to(&input.client_id)?;
        self.ensure_resource_is_protected(input.resource.as_deref())?;
        let refresh_token = self.secret_generator.generate();
        connection.renew_refresh_token(&refresh_token);
        self.save_connection(&connection).await?;
        let access_token = self.issue_access_token(&connection)?;

        Ok((&connection, access_token, refresh_token).into())
    }

    async fn retrieve_connection(
        &self,
        refresh_token: &str,
    ) -> Result<AssistantConnection, RefreshAssistantTokensError> {
        self.assistant_connection_gateway
            .find_one_by_refresh_token(refresh_token)
            .await?
            .ok_or_else(|| RefreshTokenNotFoundError.into())
    }

    fn ensure_resource_is_protected(
        &self,
        resource: Option<&str>,
    ) -> Result<(), RefreshAssistantTokensError> {
        if self.authorization_server.protects(resource) {
            Ok(())
        } else {
            Err(UnsupportedResourceError.into())
        }
    }

    async fn save_connection(
        &self,
        connection: &AssistantConnection,
    ) -> Result<(), RefreshAssistantTokensError> {
        Ok(self.assistant_connection_gateway.save(connection).await?)
    }

    fn issue_access_token(
        &self,
        connection: &AssistantConnection,
    ) -> Result<AssistantAccessToken, RefreshAssistantTokensError> {
        Ok(self
            .assistant_access_tokens
            .issue(&AssistantAccessGrant::from(connection))?)
    }
}
