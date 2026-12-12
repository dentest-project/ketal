use super::Path;
use uuid::Uuid;

impl Path {
    pub(crate) fn id(&self) -> Uuid {
        self.id
    }
}
