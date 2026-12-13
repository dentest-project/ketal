use crate::{
    business::{
        entities::assistant_connection::assistant_connection_gateway::{
            AssistantConnectionGateway, AssistantConnectionGatewayError,
        },
        services::{AssistantAccessGrant, AssistantAccessTokens},
    },
    infrastructure::transaction::{TransactionError, run_in_transaction},
};
use std::sync::Arc;

#[derive(Clone)]
pub struct AssistantAccess {
    assistant_access_tokens: Arc<dyn AssistantAccessTokens>,
    assistant_connection_gateway: Arc<dyn AssistantConnectionGateway>,
}

impl AssistantAccess {
    pub fn new(
        assistant_access_tokens: Arc<dyn AssistantAccessTokens>,
        assistant_connection_gateway: Arc<dyn AssistantConnectionGateway>,
    ) -> Self {
        Self {
            assistant_access_tokens,
            assistant_connection_gateway,
        }
    }

    pub async fn granted_by(&self, token: &str) -> Option<AssistantAccessGrant> {
        let grant = self.assistant_access_tokens.read(token)?;

        self.is_still_connected(&grant)
            .await
            .ok()
            .filter(|is_connected| *is_connected)
            .map(|_| grant)
    }

    async fn is_still_connected(
        &self,
        grant: &AssistantAccessGrant,
    ) -> Result<bool, TransactionError> {
        run_in_transaction(async {
            self.assistant_connection_gateway
                .find_one_by_id(grant.connection_id)
                .await
                .map(|connection| connection.is_some())
                .map_err(|error| match error {
                    AssistantConnectionGatewayError::Gateway(error) => error.into(),
                    AssistantConnectionGatewayError::Unexpected(error) => error.into(),
                })
        })
        .await
    }
}
