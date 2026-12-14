use super::{AccessToken, AccessTokenLifetime};
use crate::business::{
    OwnedEntityBuilder,
    entities::{assistant_scope::AssistantScope, user::User},
    services::secret_generator::hashed,
};
use std::time::SystemTime;
use uuid::Uuid;

pub struct AccessTokenBuilder {
    entity: AccessToken,
}

impl AccessTokenBuilder {
    pub fn with_name(mut self, name: String) -> Self {
        self.entity.name = name;
        self
    }

    pub fn with_scopes(mut self, mut scopes: Vec<AssistantScope>) -> Self {
        scopes.sort();
        scopes.dedup();
        self.entity.scopes = scopes;
        self
    }

    pub fn with_secret(mut self, secret: &str) -> Self {
        self.entity.secret_hash = hashed(secret);
        self
    }

    pub fn with_lifetime(mut self, lifetime: AccessTokenLifetime) -> Self {
        self.entity.expires_at = lifetime.ending_after(self.entity.created_at);
        self
    }
}

impl OwnedEntityBuilder<AccessToken, User> for AccessTokenBuilder {
    fn within(user: &User) -> Self {
        let now = SystemTime::now();

        Self {
            entity: AccessToken {
                id: Uuid::new_v4(),
                user: user.clone(),
                name: String::new(),
                scopes: Vec::new(),
                secret_hash: String::new(),
                created_at: now,
                expires_at: AccessTokenLifetime::default().ending_after(now),
                last_used_at: None,
            },
        }
    }

    fn build(self) -> AccessToken {
        self.entity
    }
}
