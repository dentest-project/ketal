use super::Feature;
use uuid::Uuid;

impl Feature {
    pub(crate) fn id(&self) -> Uuid {
        self.id
    }
}
