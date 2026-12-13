#![cfg(test)]

use crate::business::{
    entities::{
        assistant_connection::{
            AssistantConnection,
            assistant_connection_gateway::{AssistantConnectionGateway, GatewayFuture},
        },
        user::User,
    },
    in_memory_database::InMemoryDatabase,
    services::secret_generator::hashed,
};
use std::sync::Arc;
use uuid::Uuid;

pub struct InMemoryAssistantConnectionGateway {
    database: Arc<InMemoryDatabase>,
}

impl InMemoryAssistantConnectionGateway {
    pub(crate) fn new(database: Arc<InMemoryDatabase>) -> Self {
        Self { database }
    }
}

impl AssistantConnectionGateway for InMemoryAssistantConnectionGateway {
    fn save<'a>(&'a self, connection: &'a AssistantConnection) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            self.database
                .assistant_connections
                .lock()?
                .insert(connection.id, connection.clone());

            Ok(())
        })
    }

    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<AssistantConnection>> {
        Box::pin(async move {
            Ok(self
                .database
                .assistant_connections
                .lock()?
                .get(&id)
                .cloned())
        })
    }

    fn find_one_by_refresh_token<'a>(
        &'a self,
        refresh_token: &'a str,
    ) -> GatewayFuture<'a, Option<AssistantConnection>> {
        Box::pin(async move {
            let refresh_token_hash = hashed(refresh_token);

            Ok(self
                .database
                .assistant_connections
                .lock()?
                .values()
                .find(|connection| connection.refresh_token_hash == refresh_token_hash)
                .cloned())
        })
    }

    fn find_by_user<'a>(&'a self, user: &'a User) -> GatewayFuture<'a, Vec<AssistantConnection>> {
        Box::pin(async move {
            let mut connections: Vec<AssistantConnection> = self
                .database
                .assistant_connections
                .lock()?
                .values()
                .filter(|connection| connection.user.id == user.id)
                .cloned()
                .collect();
            connections.sort_by_key(|connection| connection.connected_at);

            Ok(connections)
        })
    }

    fn delete<'a>(&'a self, connection: &'a AssistantConnection) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            self.database
                .assistant_connections
                .lock()?
                .remove(&connection.id);

            Ok(())
        })
    }
}
