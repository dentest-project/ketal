use super::AssistantConnection;
use crate::business::{
    OwnedEntityBuilder, entities::assistant_authorization_code::AssistantAuthorizationCode,
};
use std::time::SystemTime;
use uuid::Uuid;

pub struct AssistantConnectionBuilder {
    entity: AssistantConnection,
}

impl OwnedEntityBuilder<AssistantConnection, AssistantAuthorizationCode>
    for AssistantConnectionBuilder
{
    fn within(code: &AssistantAuthorizationCode) -> Self {
        let now = SystemTime::now();

        Self {
            entity: AssistantConnection {
                id: Uuid::new_v4(),
                user: code.user.clone(),
                assistant_id: code.assistant_id.clone(),
                assistant_name: code.assistant_name.clone(),
                scopes: code.scopes.clone(),
                refresh_token_hash: String::new(),
                refreshable_until: now,
                connected_at: now,
            },
        }
    }

    fn build(self) -> AssistantConnection {
        self.entity
    }
}
