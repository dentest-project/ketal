use super::{DEFAULT_DESCRIPTION, Feature, FeatureStatus};
use crate::business::{OwnedEntityBuilder, entities::path::Path};
use uuid::Uuid;

pub struct FeatureBuilder {
    entity: Feature,
}

impl FeatureBuilder {
    pub fn with_title(mut self, title: String) -> Self {
        self.entity.slug = Feature::slug_of(&title);
        self.entity.title = title;
        self
    }
}

impl OwnedEntityBuilder<Feature, Path> for FeatureBuilder {
    fn within(folder: &Path) -> Self {
        Self {
            entity: Feature {
                id: Uuid::new_v4(),
                folder: folder.clone(),
                title: String::new(),
                slug: String::new(),
                description: DEFAULT_DESCRIPTION.to_owned(),
                status: FeatureStatus::Draft,
                tags: Vec::new(),
                issues: Vec::new(),
                scenarios: Vec::new(),
                fixtures: Vec::new(),
            },
        }
    }

    fn build(self) -> Feature {
        self.entity
    }
}
