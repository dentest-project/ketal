use super::DomainFixture;
use uuid::Uuid;

impl DomainFixture {
    pub(crate) fn id(&self) -> Uuid {
        self.id
    }
}
