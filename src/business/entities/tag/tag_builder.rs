use super::Tag;
use crate::business::{OwnedEntityBuilder, entities::project::Project};
use uuid::Uuid;

pub struct TagBuilder {
    entity: Tag,
}

impl TagBuilder {
    pub fn with_name(mut self, name: String) -> Self {
        self.entity.name = name;
        self
    }

    pub fn with_color(mut self, color: String) -> Self {
        self.entity.color = color;
        self
    }
}

impl OwnedEntityBuilder<Tag, Project> for TagBuilder {
    fn within(project: &Project) -> Self {
        Self {
            entity: Tag {
                id: Uuid::new_v4(),
                project: project.clone(),
                name: String::new(),
                color: String::new(),
            },
        }
    }

    fn build(self) -> Tag {
        self.entity
    }
}
