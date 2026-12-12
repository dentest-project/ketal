use super::Tag;
use uuid::Uuid;

impl Tag {
    pub(crate) fn id(&self) -> Uuid {
        self.id
    }
}
