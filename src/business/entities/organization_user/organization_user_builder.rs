use super::OrganizationUser;
use crate::business::{
    RelationshipBuilder,
    entities::{organization::Organization, user::User},
};

pub struct OrganizationUserBuilder {
    entity: OrganizationUser,
}

impl RelationshipBuilder<OrganizationUser, Organization, User> for OrganizationUserBuilder {
    fn between(organization: &Organization, user: &User) -> Self {
        Self {
            entity: OrganizationUser {
                organization: organization.clone(),
                user: user.clone(),
                permissions: Vec::new(),
            },
        }
    }

    fn build(self) -> OrganizationUser {
        self.entity
    }
}
