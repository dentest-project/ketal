use super::Organization;
use uuid::Uuid;

impl Organization {
    pub(crate) fn id(&self) -> Uuid {
        self.id
    }
}

impl Organization {
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn slug(&self) -> &str {
        &self.slug
    }
}
