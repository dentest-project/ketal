#![cfg(test)]

use crate::business::{
    entities::assistant::{
        Assistant,
        assistant_gateway::{AssistantGateway, GatewayFuture},
    },
    in_memory_database::InMemoryDatabase,
};
use std::sync::Arc;

pub struct InMemoryAssistantGateway {
    database: Arc<InMemoryDatabase>,
}

impl InMemoryAssistantGateway {
    pub(crate) fn new(database: Arc<InMemoryDatabase>) -> Self {
        Self { database }
    }
}

impl AssistantGateway for InMemoryAssistantGateway {
    fn save<'a>(&'a self, assistant: &'a Assistant) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            self.database
                .assistants
                .lock()?
                .insert(assistant.id.clone(), assistant.clone());

            Ok(())
        })
    }

    fn find_one_by_id<'a>(&'a self, id: &'a str) -> GatewayFuture<'a, Option<Assistant>> {
        Box::pin(async move { Ok(self.database.assistants.lock()?.get(id).cloned()) })
    }
}
