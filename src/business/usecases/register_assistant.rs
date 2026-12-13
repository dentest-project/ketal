mod default_register_assistant;
mod register_assistant_input;

use crate::business::{
    EntityBuilder,
    entities::assistant::{
        Assistant, AssistantBuilder,
        assistant_gateway::{AssistantGateway, AssistantGatewayError},
    },
    error::{
        GatewayError, InvalidRedirectUriError, UnexpectedError,
        UnsupportedAssistantAuthenticationError, use_case_error,
    },
    usecases::outputs::assistant::RegisteredAssistantOutput,
};
use jsonrpc_usecase::UseCase;
use macros::Transactional;
use std::sync::Arc;

pub use register_assistant_input::RegisterAssistantInput;

const PUBLIC_CLIENT_AUTHENTICATION: &str = "none";

pub struct RegisterAssistant {
    assistant_gateway: Arc<dyn AssistantGateway>,
}

use_case_error! {
    pub enum RegisterAssistantError {
        InvalidRedirectUri(InvalidRedirectUriError),
        UnsupportedAssistantAuthentication(UnsupportedAssistantAuthenticationError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<AssistantGatewayError> for RegisterAssistantError {
    fn from(error: AssistantGatewayError) -> Self {
        match error {
            AssistantGatewayError::Gateway(error) => error.into(),
            AssistantGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase]
impl RegisterAssistant {
    async fn execute(
        &self,
        input: RegisterAssistantInput,
    ) -> Result<RegisteredAssistantOutput, RegisterAssistantError> {
        self.ensure_assistant_is_public(input.token_endpoint_auth_method.as_deref())?;
        let assistant = AssistantBuilder::init()
            .with_name(input.client_name)
            .with_redirect_uris(input.redirect_uris)
            .build();
        assistant.ensure_redirect_uris_are_safe()?;
        self.save_assistant(&assistant).await?;

        Ok((&assistant).into())
    }

    fn ensure_assistant_is_public(
        &self,
        authentication: Option<&str>,
    ) -> Result<(), RegisterAssistantError> {
        match authentication {
            None | Some(PUBLIC_CLIENT_AUTHENTICATION) => Ok(()),
            Some(_) => Err(UnsupportedAssistantAuthenticationError.into()),
        }
    }

    async fn save_assistant(&self, assistant: &Assistant) -> Result<(), RegisterAssistantError> {
        Ok(self.assistant_gateway.save(assistant).await?)
    }
}
