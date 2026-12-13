mod default_deny_assistant_authorization_request;
mod deny_assistant_authorization_request_input;

use crate::{
    business::{
        entities::assistant_authorization_request::{
            AssistantAuthorizationRequest,
            assistant_authorization_request_gateway::{
                AssistantAuthorizationRequestGateway, AssistantAuthorizationRequestGatewayError,
            },
        },
        error::{
            AssistantAuthorizationRequestExpiredError, AssistantAuthorizationRequestNotFoundError,
            GatewayError, UnexpectedError, use_case_error,
        },
        services::AuthorizationServer,
        usecases::outputs::assistant::AssistantRedirectionOutput,
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::UseCase;
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use deny_assistant_authorization_request_input::DenyAssistantAuthorizationRequestInput;

pub struct DenyAssistantAuthorizationRequest {
    assistant_authorization_request_gateway: Arc<dyn AssistantAuthorizationRequestGateway>,
    authorization_server: Arc<dyn AuthorizationServer>,
}

use_case_error! {
    pub enum DenyAssistantAuthorizationRequestError {
        AssistantAuthorizationRequestNotFound(AssistantAuthorizationRequestNotFoundError),
        AssistantAuthorizationRequestExpired(AssistantAuthorizationRequestExpiredError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<AssistantAuthorizationRequestGatewayError> for DenyAssistantAuthorizationRequestError {
    fn from(error: AssistantAuthorizationRequestGatewayError) -> Self {
        match error {
            AssistantAuthorizationRequestGatewayError::Gateway(error) => error.into(),
            AssistantAuthorizationRequestGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl DenyAssistantAuthorizationRequest {
    async fn execute(
        &self,
        input: DenyAssistantAuthorizationRequestInput,
    ) -> Result<AssistantRedirectionOutput, DenyAssistantAuthorizationRequestError> {
        let request = self.retrieve_request(input.request_id).await?;
        request.ensure_awaits_approval()?;
        self.forget_request(&request).await?;

        Ok(AssistantRedirectionOutput {
            redirect_uri: request.refusal(&self.authorization_server.issuer()),
        })
    }

    async fn retrieve_request(
        &self,
        request_id: Uuid,
    ) -> Result<AssistantAuthorizationRequest, DenyAssistantAuthorizationRequestError> {
        self.assistant_authorization_request_gateway
            .find_one_by_id(request_id)
            .await?
            .ok_or_else(|| AssistantAuthorizationRequestNotFoundError.into())
    }

    async fn forget_request(
        &self,
        request: &AssistantAuthorizationRequest,
    ) -> Result<(), DenyAssistantAuthorizationRequestError> {
        Ok(self
            .assistant_authorization_request_gateway
            .delete(request)
            .await?)
    }
}
