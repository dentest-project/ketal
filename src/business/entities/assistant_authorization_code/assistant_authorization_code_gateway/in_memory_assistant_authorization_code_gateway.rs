#![cfg(test)]

use crate::business::{
    entities::assistant_authorization_code::{
        AssistantAuthorizationCode,
        assistant_authorization_code_gateway::{AssistantAuthorizationCodeGateway, GatewayFuture},
    },
    in_memory_database::InMemoryDatabase,
    services::secret_generator::hashed,
};
use std::sync::Arc;

pub struct InMemoryAssistantAuthorizationCodeGateway {
    database: Arc<InMemoryDatabase>,
}

impl InMemoryAssistantAuthorizationCodeGateway {
    pub(crate) fn new(database: Arc<InMemoryDatabase>) -> Self {
        Self { database }
    }
}

impl AssistantAuthorizationCodeGateway for InMemoryAssistantAuthorizationCodeGateway {
    fn save<'a>(&'a self, code: &'a AssistantAuthorizationCode) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            self.database
                .assistant_authorization_codes
                .lock()?
                .insert(code.id, code.clone());

            Ok(())
        })
    }

    fn find_one_by_code<'a>(
        &'a self,
        code: &'a str,
    ) -> GatewayFuture<'a, Option<AssistantAuthorizationCode>> {
        Box::pin(async move {
            let code_hash = hashed(code);

            Ok(self
                .database
                .assistant_authorization_codes
                .lock()?
                .values()
                .find(|code| code.code_hash == code_hash)
                .cloned())
        })
    }

    fn delete<'a>(&'a self, code: &'a AssistantAuthorizationCode) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            self.database
                .assistant_authorization_codes
                .lock()?
                .remove(&code.id);

            Ok(())
        })
    }
}
