pub mod organization_builder;
pub mod organization_gateway;
pub mod organization_presenter;

#[cfg(test)]
mod organization_test_stub;

pub use organization_builder::OrganizationBuilder;

use super::organization_user::OrganizationUser;
use crate::business::error::{OrganizationArchivedError, OrganizationNotArchivedError};
use std::time::SystemTime;
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Organization {
    pub(super) id: Uuid,
    name: String,
    slug: String,
    archived_at: Option<SystemTime>,
}

impl Organization {
    pub(crate) fn rename(&mut self, name: String) {
        self.slug = slug_from_name(&name);
        self.name = name;
    }

    pub(crate) fn archive(&mut self) -> Result<(), OrganizationArchivedError> {
        self.ensure_is_not_archived()?;
        self.archived_at = Some(SystemTime::now());

        Ok(())
    }

    pub(crate) fn unarchive(&mut self) -> Result<(), OrganizationNotArchivedError> {
        if !self.is_archived() {
            return Err(OrganizationNotArchivedError);
        }
        self.archived_at = None;

        Ok(())
    }

    pub(crate) fn archive_when_its_last_administrator_leaves(
        &mut self,
        leaving_membership: &OrganizationUser,
        members: &[OrganizationUser],
    ) -> bool {
        if self.is_archived() || !leaving_membership.is_the_last_administrator_among(members) {
            return false;
        }
        self.archived_at = Some(SystemTime::now());

        true
    }

    pub(crate) fn is_archived(&self) -> bool {
        self.archived_at.is_some()
    }

    pub(crate) fn ensure_is_not_archived(&self) -> Result<(), OrganizationArchivedError> {
        if self.is_archived() {
            Err(OrganizationArchivedError)
        } else {
            Ok(())
        }
    }
}

fn slug_from_name(name: &str) -> String {
    let mut slug = slug::slugify(name);

    if slug.is_empty() {
        let encoded_name: String = name
            .to_lowercase()
            .bytes()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        slug = format!("organization-{encoded_name}");
    }

    slug.chars().take(255).collect()
}
