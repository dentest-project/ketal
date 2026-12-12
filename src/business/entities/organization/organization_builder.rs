use super::{Organization, slug_from_name};
use crate::business::EntityBuilder;
use uuid::Uuid;

pub struct OrganizationBuilder {
    entity: Organization,
}

impl OrganizationBuilder {
    pub fn with_name(mut self, name: String) -> Self {
        self.entity.slug = slug_from_name(&name);
        self.entity.name = name;
        self
    }
}

impl EntityBuilder<Organization> for OrganizationBuilder {
    fn init() -> Self {
        Self {
            entity: Organization {
                id: Uuid::new_v4(),
                name: String::new(),
                slug: String::new(),
                archived_at: None,
            },
        }
    }

    fn build(self) -> Organization {
        self.entity
    }
}
