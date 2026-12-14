#![cfg(test)]

use crate::business::{
    entities::{
        access_token::{
            AccessToken,
            access_token_gateway::{AccessTokenGateway, GatewayFuture},
        },
        user::User,
    },
    in_memory_database::InMemoryDatabase,
    services::secret_generator::hashed,
};
use std::sync::Arc;
use uuid::Uuid;

pub struct InMemoryAccessTokenGateway {
    database: Arc<InMemoryDatabase>,
}

impl InMemoryAccessTokenGateway {
    pub(crate) fn new(database: Arc<InMemoryDatabase>) -> Self {
        Self { database }
    }
}

impl AccessTokenGateway for InMemoryAccessTokenGateway {
    fn save<'a>(&'a self, access_token: &'a AccessToken) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            self.database
                .access_tokens
                .lock()?
                .insert(access_token.id, access_token.clone());

            Ok(())
        })
    }

    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<AccessToken>> {
        Box::pin(async move { Ok(self.database.access_tokens.lock()?.get(&id).cloned()) })
    }

    fn find_one_by_secret<'a>(&'a self, secret: &'a str) -> GatewayFuture<'a, Option<AccessToken>> {
        Box::pin(async move {
            let secret_hash = hashed(secret);

            Ok(self
                .database
                .access_tokens
                .lock()?
                .values()
                .find(|access_token| access_token.secret_hash == secret_hash)
                .cloned())
        })
    }

    fn find_by_user<'a>(&'a self, user: &'a User) -> GatewayFuture<'a, Vec<AccessToken>> {
        Box::pin(async move {
            let mut access_tokens: Vec<AccessToken> = self
                .database
                .access_tokens
                .lock()?
                .values()
                .filter(|access_token| access_token.user.id == user.id)
                .cloned()
                .collect();
            access_tokens.sort_by_key(|access_token| access_token.created_at);

            Ok(access_tokens)
        })
    }

    fn delete<'a>(&'a self, access_token: &'a AccessToken) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            self.database.access_tokens.lock()?.remove(&access_token.id);

            Ok(())
        })
    }
}
