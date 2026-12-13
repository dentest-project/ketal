use super::Assistant;
use crate::business::EntityBuilder;
use uuid::Uuid;

pub struct AssistantBuilder {
    entity: Assistant,
}

impl AssistantBuilder {
    pub fn identified_by(mut self, id: String) -> Self {
        self.entity.id = id;
        self
    }

    pub fn with_name(mut self, name: String) -> Self {
        self.entity.name = name;
        self
    }

    pub fn with_redirect_uris(mut self, redirect_uris: Vec<String>) -> Self {
        self.entity.redirect_uris = redirect_uris;
        self
    }
}

impl EntityBuilder<Assistant> for AssistantBuilder {
    fn init() -> Self {
        Self {
            entity: Assistant {
                id: Uuid::new_v4().to_string(),
                name: String::new(),
                redirect_uris: Vec::new(),
            },
        }
    }

    fn build(self) -> Assistant {
        self.entity
    }
}
