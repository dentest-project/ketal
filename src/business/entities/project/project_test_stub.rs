use super::Project;
use crate::business::entities::path::Path;
use uuid::Uuid;

impl Project {
    pub(crate) fn id(&self) -> Uuid {
        self.id
    }

    pub(crate) fn root_folder(&self) -> Option<&Path> {
        self.root_path.as_ref()
    }
}
