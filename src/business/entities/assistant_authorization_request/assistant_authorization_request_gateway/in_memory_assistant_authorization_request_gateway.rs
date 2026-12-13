#![cfg(test)]

use crate::business::{
    entities::assistant_authorization_request::{
        AssistantAuthorizationRequest,
        assistant_authorization_request_gateway::{
            AssistantAuthorizationRequestGateway, GatewayFuture,
        },
    },
    in_memory_database::InMemoryDatabase,
};
use std::sync::Arc;
use uuid::Uuid;

pub struct InMemoryAssistantAuthorizationRequestGateway {
    database: Arc<InMemoryDatabase>,
}

impl InMemoryAssistantAuthorizationRequestGateway {
    pub(crate) fn new(database: Arc<InMemoryDatabase>) -> Self {
        Self { database }
    }
}

impl AssistantAuthorizationRequestGateway for InMemoryAssistantAuthorizationRequestGateway {
    fn save<'a>(&'a self, request: &'a AssistantAuthorizationRequest) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            self.database
                .assistant_authorization_requests
                .lock()?
                .insert(request.id, request.clone());

            Ok(())
        })
    }

    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<AssistantAuthorizationRequest>> {
        Box::pin(async move {
            Ok(self
                .database
                .assistant_authorization_requests
                .lock()?
                .get(&id)
                .cloned())
        })
    }

    fn delete<'a>(&'a self, request: &'a AssistantAuthorizationRequest) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            self.database
                .assistant_authorization_requests
                .lock()?
                .remove(&request.id);

            Ok(())
        })
    }
}
