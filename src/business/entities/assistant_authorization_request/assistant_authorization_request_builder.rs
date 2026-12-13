use super::AssistantAuthorizationRequest;
use crate::business::{
    OwnedEntityBuilder,
    entities::{assistant::Assistant, assistant_scope::AssistantScope},
};
use std::time::SystemTime;
use uuid::Uuid;

pub struct AssistantAuthorizationRequestBuilder {
    entity: AssistantAuthorizationRequest,
}

impl AssistantAuthorizationRequestBuilder {
    pub fn redirecting_to(mut self, redirect_uri: String) -> Self {
        self.entity.redirect_uri = redirect_uri;
        self
    }

    pub fn with_state(mut self, state: Option<String>) -> Self {
        self.entity.state = state;
        self
    }

    pub fn with_code_challenge(mut self, code_challenge: String) -> Self {
        self.entity.code_challenge = code_challenge;
        self
    }

    pub fn with_scopes(mut self, scopes: Vec<AssistantScope>) -> Self {
        self.entity.scopes = scopes;
        self
    }
}

impl OwnedEntityBuilder<AssistantAuthorizationRequest, Assistant>
    for AssistantAuthorizationRequestBuilder
{
    fn within(assistant: &Assistant) -> Self {
        Self {
            entity: AssistantAuthorizationRequest {
                id: Uuid::new_v4(),
                assistant_id: assistant.id.clone(),
                assistant_name: assistant.name.clone(),
                redirect_uri: String::new(),
                state: None,
                code_challenge: String::new(),
                scopes: Vec::new(),
                requested_at: SystemTime::now(),
            },
        }
    }

    fn build(self) -> AssistantAuthorizationRequest {
        self.entity
    }
}
