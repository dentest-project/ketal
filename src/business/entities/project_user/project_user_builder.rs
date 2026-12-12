use super::ProjectUser;
use crate::business::{
    RelationshipBuilder,
    entities::{project::Project, user::User},
};

pub struct ProjectUserBuilder {
    entity: ProjectUser,
}

impl RelationshipBuilder<ProjectUser, Project, User> for ProjectUserBuilder {
    fn between(project: &Project, user: &User) -> Self {
        Self {
            entity: ProjectUser {
                project: project.clone(),
                user: user.clone(),
                permissions: Vec::new(),
                pull_token: String::new(),
            },
        }
    }

    fn build(self) -> ProjectUser {
        self.entity
    }
}
