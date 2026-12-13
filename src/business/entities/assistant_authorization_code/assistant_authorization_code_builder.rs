use super::AssistantAuthorizationCode;
use crate::business::{
    RelationshipBuilder,
    entities::{assistant_authorization_request::AssistantAuthorizationRequest, user::User},
    services::secret_generator::hashed,
};
use std::time::SystemTime;
use uuid::Uuid;

pub struct AssistantAuthorizationCodeBuilder {
    entity: AssistantAuthorizationCode,
}

impl AssistantAuthorizationCodeBuilder {
    pub fn with_code(mut self, code: &str) -> Self {
        self.entity.code_hash = hashed(code);
        self
    }
}

impl RelationshipBuilder<AssistantAuthorizationCode, AssistantAuthorizationRequest, User>
    for AssistantAuthorizationCodeBuilder
{
    fn between(request: &AssistantAuthorizationRequest, user: &User) -> Self {
        Self {
            entity: AssistantAuthorizationCode {
                id: Uuid::new_v4(),
                code_hash: String::new(),
                user: user.clone(),
                assistant_id: request.assistant_id.clone(),
                assistant_name: request.assistant_name.clone(),
                redirect_uri: request.redirect_uri.clone(),
                state: request.state.clone(),
                code_challenge: request.code_challenge.clone(),
                scopes: request.scopes.clone(),
                issued_at: SystemTime::now(),
            },
        }
    }

    fn build(self) -> AssistantAuthorizationCode {
        self.entity
    }
}
