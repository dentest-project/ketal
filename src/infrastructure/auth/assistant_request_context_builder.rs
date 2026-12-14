use super::{assistant_access::AssistantAccess, request_context_builder::bearer_token};
use crate::{
    business::{
        RequestContext,
        entities::user::{
            User,
            user_gateway::{UserGateway, UserGatewayError},
        },
    },
    infrastructure::transaction::{TransactionError, run_in_transaction},
};
use jsonrpc_usecase::ContextBuilderRequest;
use std::sync::Arc;

#[derive(Clone)]
pub struct AssistantRequestContextBuilder {
    assistant_access: AssistantAccess,
    user_gateway: Arc<dyn UserGateway>,
}

impl AssistantRequestContextBuilder {
    pub fn new(assistant_access: AssistantAccess, user_gateway: Arc<dyn UserGateway>) -> Self {
        Self {
            assistant_access,
            user_gateway,
        }
    }

    pub async fn build(&self, request: ContextBuilderRequest) -> RequestContext {
        let user = match bearer_token(request.headers()) {
            Some(token) => self.user_granting(token).await,
            None => None,
        };

        RequestContext::of_signed_in(user)
    }

    async fn user_granting(&self, token: &str) -> Option<User> {
        let grant = self.assistant_access.granted_by(token).await?;

        self.find_user_by_username(&grant.username)
            .await
            .ok()
            .flatten()
    }

    async fn find_user_by_username(
        &self,
        username: &str,
    ) -> Result<Option<User>, TransactionError> {
        run_in_transaction(async {
            self.user_gateway
                .find_one_by_username(username)
                .await
                .map_err(|error| match error {
                    UserGatewayError::Gateway(error) => error.into(),
                    UserGatewayError::Unexpected(error) => error.into(),
                })
        })
        .await
    }
}
