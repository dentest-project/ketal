mod default_exchange_assistant_authorization_code;
mod exchange_assistant_authorization_code_input;

use crate::business::{
    OwnedEntityBuilder,
    entities::{
        assistant_authorization_code::{
            AssistantAuthorizationCode,
            assistant_authorization_code_gateway::{
                AssistantAuthorizationCodeGateway, AssistantAuthorizationCodeGatewayError,
            },
        },
        assistant_connection::{
            AssistantConnection, AssistantConnectionBuilder,
            assistant_connection_gateway::{
                AssistantConnectionGateway, AssistantConnectionGatewayError,
            },
        },
    },
    error::{
        AuthorizationCodeExpiredError, AuthorizationCodeNotFoundError, CodeVerifierMismatchError,
        GatewayError, GrantIssuedToAnotherAssistantError, RedirectUriMismatchError,
        TokenGeneratorError, UnexpectedError, UnsupportedResourceError, use_case_error,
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

pub use exchange_assistant_authorization_code_input::ExchangeAssistantAuthorizationCodeInput;

pub struct ExchangeAssistantAuthorizationCode {
    assistant_authorization_code_gateway: Arc<dyn AssistantAuthorizationCodeGateway>,
    assistant_connection_gateway: Arc<dyn AssistantConnectionGateway>,
    secret_generator: Arc<dyn SecretGenerator>,
    assistant_access_tokens: Arc<dyn AssistantAccessTokens>,
    authorization_server: Arc<dyn AuthorizationServer>,
}

use_case_error! {
    pub enum ExchangeAssistantAuthorizationCodeError {
        AuthorizationCodeNotFound(AuthorizationCodeNotFoundError),
        AuthorizationCodeExpired(AuthorizationCodeExpiredError),
        GrantIssuedToAnotherAssistant(GrantIssuedToAnotherAssistantError),
        RedirectUriMismatch(RedirectUriMismatchError),
        CodeVerifierMismatch(CodeVerifierMismatchError),
        UnsupportedResource(UnsupportedResourceError),
        TokenGenerator(TokenGeneratorError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<AssistantAuthorizationCodeGatewayError> for ExchangeAssistantAuthorizationCodeError {
    fn from(error: AssistantAuthorizationCodeGatewayError) -> Self {
        match error {
            AssistantAuthorizationCodeGatewayError::Gateway(error) => error.into(),
            AssistantAuthorizationCodeGatewayError::Unexpected(error) => error.into(),
        }
    }
}

impl From<AssistantConnectionGatewayError> for ExchangeAssistantAuthorizationCodeError {
    fn from(error: AssistantConnectionGatewayError) -> Self {
        match error {
            AssistantConnectionGatewayError::Gateway(error) => error.into(),
            AssistantConnectionGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase]
impl ExchangeAssistantAuthorizationCode {
    async fn execute(
        &self,
        input: ExchangeAssistantAuthorizationCodeInput,
    ) -> Result<AssistantTokensOutput, ExchangeAssistantAuthorizationCodeError> {
        let authorization_code = self.retrieve_authorization_code(&input.code).await?;
        authorization_code.ensure_still_valid()?;
        authorization_code.ensure_issued_to(&input.client_id)?;
        authorization_code.ensure_redirects_to(&input.redirect_uri)?;
        authorization_code.ensure_verified_by(&input.code_verifier)?;
        self.ensure_resource_is_protected(input.resource.as_deref())?;
        self.forget_authorization_code(&authorization_code).await?;
        let mut connection = AssistantConnectionBuilder::within(&authorization_code).build();
        let refresh_token = self.secret_generator.generate();
        connection.renew_refresh_token(&refresh_token);
        self.save_connection(&connection).await?;
        let access_token = self.issue_access_token(&connection)?;

        Ok((&connection, access_token, refresh_token).into())
    }

    async fn retrieve_authorization_code(
        &self,
        code: &str,
    ) -> Result<AssistantAuthorizationCode, ExchangeAssistantAuthorizationCodeError> {
        self.assistant_authorization_code_gateway
            .find_one_by_code(code)
            .await?
            .ok_or_else(|| AuthorizationCodeNotFoundError.into())
    }

    fn ensure_resource_is_protected(
        &self,
        resource: Option<&str>,
    ) -> Result<(), ExchangeAssistantAuthorizationCodeError> {
        if self.authorization_server.protects(resource) {
            Ok(())
        } else {
            Err(UnsupportedResourceError.into())
        }
    }

    async fn forget_authorization_code(
        &self,
        authorization_code: &AssistantAuthorizationCode,
    ) -> Result<(), ExchangeAssistantAuthorizationCodeError> {
        Ok(self
            .assistant_authorization_code_gateway
            .delete(authorization_code)
            .await?)
    }

    async fn save_connection(
        &self,
        connection: &AssistantConnection,
    ) -> Result<(), ExchangeAssistantAuthorizationCodeError> {
        Ok(self.assistant_connection_gateway.save(connection).await?)
    }

    fn issue_access_token(
        &self,
        connection: &AssistantConnection,
    ) -> Result<AssistantAccessToken, ExchangeAssistantAuthorizationCodeError> {
        Ok(self
            .assistant_access_tokens
            .issue(&AssistantAccessGrant::from(connection))?)
    }
}
