use super::{Project, ProjectVisibility, slug_from_title};
use crate::business::{
    EntityBuilder,
    entities::{organization::Organization, path::PathBuilder},
};
use uuid::Uuid;

const ROOT_FOLDER_NAME: &str = "/";

pub struct ProjectBuilder {
    entity: Project,
}

impl ProjectBuilder {
    pub fn with_title(mut self, title: String) -> Self {
        self.entity.slug = slug_from_title(&title);
        self.entity.title = title;
        self
    }

    pub fn with_description(mut self, description: String) -> Self {
        self.entity.description = description;
        self
    }

    pub fn with_visibility(mut self, visibility: ProjectVisibility) -> Self {
        self.entity.visibility = visibility;
        self
    }

    pub fn within(mut self, organization: &Organization) -> Self {
        self.entity.organization = Some(organization.clone());
        self
    }
}

impl EntityBuilder<Project> for ProjectBuilder {
    fn init() -> Self {
        Self {
            entity: Project {
                id: Uuid::new_v4(),
                title: String::new(),
                slug: String::new(),
                description: String::new(),
                visibility: ProjectVisibility::Private,
                root_path: Some(
                    PathBuilder::init()
                        .with_name(ROOT_FOLDER_NAME.to_owned())
                        .build(),
                ),
                organization: None,
                archived_at: None,
            },
        }
    }

    fn build(self) -> Project {
        self.entity
    }
}
