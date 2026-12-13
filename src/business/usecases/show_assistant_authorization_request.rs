mod default_show_assistant_authorization_request;
mod show_assistant_authorization_request_input;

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
        usecases::outputs::assistant::AssistantAuthorizationRequestOutput,
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::UseCase;
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use show_assistant_authorization_request_input::ShowAssistantAuthorizationRequestInput;

pub struct ShowAssistantAuthorizationRequest {
    assistant_authorization_request_gateway: Arc<dyn AssistantAuthorizationRequestGateway>,
}

use_case_error! {
    pub enum ShowAssistantAuthorizationRequestError {
        AssistantAuthorizationRequestNotFound(AssistantAuthorizationRequestNotFoundError),
        AssistantAuthorizationRequestExpired(AssistantAuthorizationRequestExpiredError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<AssistantAuthorizationRequestGatewayError> for ShowAssistantAuthorizationRequestError {
    fn from(error: AssistantAuthorizationRequestGatewayError) -> Self {
        match error {
            AssistantAuthorizationRequestGatewayError::Gateway(error) => error.into(),
            AssistantAuthorizationRequestGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl ShowAssistantAuthorizationRequest {
    async fn execute(
        &self,
        input: ShowAssistantAuthorizationRequestInput,
    ) -> Result<AssistantAuthorizationRequestOutput, ShowAssistantAuthorizationRequestError> {
        let request = self.retrieve_request(input.request_id).await?;
        request.ensure_awaits_approval()?;

        Ok((&request).into())
    }

    async fn retrieve_request(
        &self,
        request_id: Uuid,
    ) -> Result<AssistantAuthorizationRequest, ShowAssistantAuthorizationRequestError> {
        self.assistant_authorization_request_gateway
            .find_one_by_id(request_id)
            .await?
            .ok_or_else(|| AssistantAuthorizationRequestNotFoundError.into())
    }
}
