mod default_disconnect_assistant;
mod disconnect_assistant_input;

use crate::{
    business::{
        RequestContext,
        entities::{
            assistant_connection::{
                AssistantConnection,
                assistant_connection_gateway::{
                    AssistantConnectionGateway, AssistantConnectionGatewayError,
                },
            },
            user::User,
        },
        error::{AssistantConnectionNotFoundError, GatewayError, UnexpectedError, use_case_error},
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use disconnect_assistant_input::DisconnectAssistantInput;

pub struct DisconnectAssistant {
    assistant_connection_gateway: Arc<dyn AssistantConnectionGateway>,
}

use_case_error! {
    pub enum DisconnectAssistantError {
        AssistantConnectionNotFound(AssistantConnectionNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<AssistantConnectionGatewayError> for DisconnectAssistantError {
    fn from(error: AssistantConnectionGatewayError) -> Self {
        match error {
            AssistantConnectionGatewayError::Gateway(error) => error.into(),
            AssistantConnectionGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl DisconnectAssistant {
    async fn execute(
        &self,
        input: DisconnectAssistantInput,
    ) -> Result<(), DisconnectAssistantError> {
        let user = self.authenticated_user()?;
        let connection = self.retrieve_connection(input.connection_id).await?;
        connection.ensure_belongs_to(&user)?;
        self.delete_connection(&connection).await
    }

    fn authenticated_user(&self) -> Result<User, DisconnectAssistantError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_connection(
        &self,
        connection_id: Uuid,
    ) -> Result<AssistantConnection, DisconnectAssistantError> {
        self.assistant_connection_gateway
            .find_one_by_id(connection_id)
            .await?
            .ok_or_else(|| AssistantConnectionNotFoundError.into())
    }

    async fn delete_connection(
        &self,
        connection: &AssistantConnection,
    ) -> Result<(), DisconnectAssistantError> {
        Ok(self.assistant_connection_gateway.delete(connection).await?)
    }
}
