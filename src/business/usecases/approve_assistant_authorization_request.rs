mod approve_assistant_authorization_request_input;
mod default_approve_assistant_authorization_request;

use crate::{
    business::{
        RelationshipBuilder, RequestContext,
        entities::{
            assistant_authorization_code::{
                AssistantAuthorizationCode, AssistantAuthorizationCodeBuilder,
                assistant_authorization_code_gateway::{
                    AssistantAuthorizationCodeGateway, AssistantAuthorizationCodeGatewayError,
                },
            },
            assistant_authorization_request::{
                AssistantAuthorizationRequest,
                assistant_authorization_request_gateway::{
                    AssistantAuthorizationRequestGateway, AssistantAuthorizationRequestGatewayError,
                },
            },
            user::User,
        },
        error::{
            AssistantAuthorizationRequestExpiredError, AssistantAuthorizationRequestNotFoundError,
            GatewayError, UnexpectedError, use_case_error,
        },
        services::{AuthorizationServer, SecretGenerator},
        usecases::outputs::assistant::AssistantRedirectionOutput,
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use approve_assistant_authorization_request_input::ApproveAssistantAuthorizationRequestInput;

pub struct ApproveAssistantAuthorizationRequest {
    assistant_authorization_request_gateway: Arc<dyn AssistantAuthorizationRequestGateway>,
    assistant_authorization_code_gateway: Arc<dyn AssistantAuthorizationCodeGateway>,
    secret_generator: Arc<dyn SecretGenerator>,
    authorization_server: Arc<dyn AuthorizationServer>,
}

use_case_error! {
    pub enum ApproveAssistantAuthorizationRequestError {
        AssistantAuthorizationRequestNotFound(AssistantAuthorizationRequestNotFoundError),
        AssistantAuthorizationRequestExpired(AssistantAuthorizationRequestExpiredError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<AssistantAuthorizationRequestGatewayError> for ApproveAssistantAuthorizationRequestError {
    fn from(error: AssistantAuthorizationRequestGatewayError) -> Self {
        match error {
            AssistantAuthorizationRequestGatewayError::Gateway(error) => error.into(),
            AssistantAuthorizationRequestGatewayError::Unexpected(error) => error.into(),
        }
    }
}

impl From<AssistantAuthorizationCodeGatewayError> for ApproveAssistantAuthorizationRequestError {
    fn from(error: AssistantAuthorizationCodeGatewayError) -> Self {
        match error {
            AssistantAuthorizationCodeGatewayError::Gateway(error) => error.into(),
            AssistantAuthorizationCodeGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl ApproveAssistantAuthorizationRequest {
    async fn execute(
        &self,
        input: ApproveAssistantAuthorizationRequestInput,
    ) -> Result<AssistantRedirectionOutput, ApproveAssistantAuthorizationRequestError> {
        let user = self.authenticated_user()?;
        let request = self.retrieve_request(input.request_id).await?;
        request.ensure_awaits_approval()?;
        let code = self.secret_generator.generate();
        let authorization_code = AssistantAuthorizationCodeBuilder::between(&request, &user)
            .with_code(&code)
            .build();
        self.save_authorization_code(&authorization_code).await?;
        self.forget_request(&request).await?;

        Ok(AssistantRedirectionOutput {
            redirect_uri: authorization_code
                .redirection_with(&code, &self.authorization_server.issuer()),
        })
    }

    fn authenticated_user(&self) -> Result<User, ApproveAssistantAuthorizationRequestError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_request(
        &self,
        request_id: Uuid,
    ) -> Result<AssistantAuthorizationRequest, ApproveAssistantAuthorizationRequestError> {
        self.assistant_authorization_request_gateway
            .find_one_by_id(request_id)
            .await?
            .ok_or_else(|| AssistantAuthorizationRequestNotFoundError.into())
    }

    async fn save_authorization_code(
        &self,
        authorization_code: &AssistantAuthorizationCode,
    ) -> Result<(), ApproveAssistantAuthorizationRequestError> {
        Ok(self
            .assistant_authorization_code_gateway
            .save(authorization_code)
            .await?)
    }

    async fn forget_request(
        &self,
        request: &AssistantAuthorizationRequest,
    ) -> Result<(), ApproveAssistantAuthorizationRequestError> {
        Ok(self
            .assistant_authorization_request_gateway
            .delete(request)
            .await?)
    }
}
