use super::{Path, slug_from_name};
use crate::business::EntityBuilder;
use uuid::Uuid;

pub struct PathBuilder {
    entity: Path,
}

impl PathBuilder {
    pub fn with_name(mut self, name: String) -> Self {
        self.entity.slug = slug_from_name(&name);
        self.entity.path = name;
        self
    }

    pub fn inside(mut self, parent: &Path) -> Self {
        self.entity.parent = Some(Box::new(parent.clone()));
        self
    }
}

impl EntityBuilder<Path> for PathBuilder {
    fn init() -> Self {
        Self {
            entity: Path {
                id: Uuid::new_v4(),
                path: String::new(),
                slug: String::new(),
                summary: String::new(),
                parent: None,
            },
        }
    }

    fn build(self) -> Path {
        self.entity
    }
}
