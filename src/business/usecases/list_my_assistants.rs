mod default_list_my_assistants;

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
        error::{GatewayError, UnexpectedError, use_case_error},
        usecases::outputs::assistant::AssistantConnectionListOutput,
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;

pub struct ListMyAssistants {
    assistant_connection_gateway: Arc<dyn AssistantConnectionGateway>,
}

use_case_error! {
    pub enum ListMyAssistantsError {
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<AssistantConnectionGatewayError> for ListMyAssistantsError {
    fn from(error: AssistantConnectionGatewayError) -> Self {
        match error {
            AssistantConnectionGatewayError::Gateway(error) => error.into(),
            AssistantConnectionGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl ListMyAssistants {
    async fn execute(
        &self,
        _input: (),
    ) -> Result<AssistantConnectionListOutput, ListMyAssistantsError> {
        let user = self.authenticated_user()?;
        let connections = self.retrieve_connections(&user).await?;

        Ok(connections.as_slice().into())
    }

    fn authenticated_user(&self) -> Result<User, ListMyAssistantsError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_connections(
        &self,
        user: &User,
    ) -> Result<Vec<AssistantConnection>, ListMyAssistantsError> {
        Ok(self.assistant_connection_gateway.find_by_user(user).await?)
    }
}
