mod default_request_assistant_authorization;
mod request_assistant_authorization_input;

use crate::business::{
    OwnedEntityBuilder,
    entities::{
        assistant::{
            Assistant,
            assistant_gateway::{AssistantGateway, AssistantGatewayError},
        },
        assistant_authorization_request::{
            AssistantAuthorizationRequest, AssistantAuthorizationRequestBuilder,
            assistant_authorization_request_gateway::{
                AssistantAuthorizationRequestGateway, AssistantAuthorizationRequestGatewayError,
            },
        },
        assistant_scope::AssistantScope,
    },
    error::{
        AssistantNotFoundError, CodeChallengeRequiredError, GatewayError,
        InvalidAssistantMetadataError, InvalidRedirectUriError, UnexpectedError,
        UnsupportedResourceError, UnsupportedResponseTypeError, UnsupportedScopeError,
        use_case_error,
    },
    services::{AssistantMetadataDocuments, AuthorizationServer},
    usecases::outputs::assistant::AssistantAuthorizationRequestOutput,
};
use jsonrpc_usecase::UseCase;
use macros::Transactional;
use std::sync::Arc;

pub use request_assistant_authorization_input::RequestAssistantAuthorizationInput;

const AUTHORIZATION_CODE: &str = "code";
const SHA_256: &str = "S256";

pub struct RequestAssistantAuthorization {
    assistant_gateway: Arc<dyn AssistantGateway>,
    assistant_authorization_request_gateway: Arc<dyn AssistantAuthorizationRequestGateway>,
    assistant_metadata_documents: Arc<dyn AssistantMetadataDocuments>,
    authorization_server: Arc<dyn AuthorizationServer>,
}

use_case_error! {
    pub enum RequestAssistantAuthorizationError {
        AssistantNotFound(AssistantNotFoundError),
        InvalidAssistantMetadata(InvalidAssistantMetadataError),
        InvalidRedirectUri(InvalidRedirectUriError),
        UnsupportedResponseType(UnsupportedResponseTypeError),
        CodeChallengeRequired(CodeChallengeRequiredError),
        UnsupportedResource(UnsupportedResourceError),
        UnsupportedScope(UnsupportedScopeError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<AssistantGatewayError> for RequestAssistantAuthorizationError {
    fn from(error: AssistantGatewayError) -> Self {
        match error {
            AssistantGatewayError::Gateway(error) => error.into(),
            AssistantGatewayError::Unexpected(error) => error.into(),
        }
    }
}

impl From<AssistantAuthorizationRequestGatewayError> for RequestAssistantAuthorizationError {
    fn from(error: AssistantAuthorizationRequestGatewayError) -> Self {
        match error {
            AssistantAuthorizationRequestGatewayError::Gateway(error) => error.into(),
            AssistantAuthorizationRequestGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase]
impl RequestAssistantAuthorization {
    async fn execute(
        &self,
        input: RequestAssistantAuthorizationInput,
    ) -> Result<AssistantAuthorizationRequestOutput, RequestAssistantAuthorizationError> {
        let assistant = self.retrieve_assistant(&input.client_id).await?;
        assistant.ensure_redirects_to(&input.redirect_uri)?;
        self.ensure_response_type_is_code(&input.response_type)?;
        let code_challenge = self.ensure_code_challenge_is_sha_256(
            input.code_challenge,
            input.code_challenge_method.as_deref(),
        )?;
        self.ensure_resource_is_protected(input.resource.as_deref())?;
        let scopes = AssistantScope::requested_in(input.scope.as_deref())?;
        let request = AssistantAuthorizationRequestBuilder::within(&assistant)
            .redirecting_to(input.redirect_uri)
            .with_state(input.state)
            .with_code_challenge(code_challenge)
            .with_scopes(scopes)
            .build();
        self.save_request(&request).await?;

        Ok((&request).into())
    }

    async fn retrieve_assistant(
        &self,
        client_id: &str,
    ) -> Result<Assistant, RequestAssistantAuthorizationError> {
        if Assistant::is_described_by_a_metadata_document(client_id) {
            return Ok(self.assistant_metadata_documents.fetch(client_id).await?);
        }

        self.assistant_gateway
            .find_one_by_id(client_id)
            .await?
            .ok_or_else(|| AssistantNotFoundError.into())
    }

    fn ensure_response_type_is_code(
        &self,
        response_type: &str,
    ) -> Result<(), RequestAssistantAuthorizationError> {
        if response_type == AUTHORIZATION_CODE {
            Ok(())
        } else {
            Err(UnsupportedResponseTypeError.into())
        }
    }

    fn ensure_code_challenge_is_sha_256(
        &self,
        code_challenge: Option<String>,
        method: Option<&str>,
    ) -> Result<String, RequestAssistantAuthorizationError> {
        match (code_challenge, method) {
            (Some(code_challenge), Some(SHA_256)) if !code_challenge.is_empty() => {
                Ok(code_challenge)
            }
            _ => Err(CodeChallengeRequiredError.into()),
        }
    }

    fn ensure_resource_is_protected(
        &self,
        resource: Option<&str>,
    ) -> Result<(), RequestAssistantAuthorizationError> {
        if self.authorization_server.protects(resource) {
            Ok(())
        } else {
            Err(UnsupportedResourceError.into())
        }
    }

    async fn save_request(
        &self,
        request: &AssistantAuthorizationRequest,
    ) -> Result<(), RequestAssistantAuthorizationError> {
        Ok(self
            .assistant_authorization_request_gateway
            .save(request)
            .await?)
    }
}
