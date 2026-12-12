#![cfg(test)]

use crate::business::{
    entities::{
        organization::Organization,
        organization_user::{
            OrganizationPermission, OrganizationUser,
            organization_user_gateway::{
                GatewayFuture, OrganizationUserGateway, OrganizationUserGatewayError,
            },
        },
        project::Project,
        user::User,
    },
    error::{UnexpectedError, UserAlreadyPartOfOrganizationError},
    in_memory_database::InMemoryDatabase,
};
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone)]
pub(crate) struct OrganizationUserRecord {
    permissions: Vec<OrganizationPermission>,
}

pub struct InMemoryOrganizationUserGateway {
    database: Arc<InMemoryDatabase>,
}

impl InMemoryOrganizationUserGateway {
    pub(crate) fn new(database: Arc<InMemoryDatabase>) -> Self {
        Self { database }
    }

    fn membership(
        &self,
        organization_id: Uuid,
        user_id: Uuid,
    ) -> Result<Option<OrganizationUser>, OrganizationUserGatewayError> {
        let record = self
            .database
            .organization_users
            .rows()?
            .remove(&(organization_id, user_id));
        let Some(record) = record else {
            return Ok(None);
        };
        let organization = self
            .database
            .organizations
            .rows()?
            .remove(&organization_id)
            .ok_or(UnexpectedError)?;
        let user = self
            .database
            .users
            .rows()?
            .remove(&user_id)
            .ok_or(UnexpectedError)?;

        Ok(Some(OrganizationUser {
            organization,
            user,
            permissions: record.permissions,
        }))
    }
}

impl OrganizationUserGateway for InMemoryOrganizationUserGateway {
    fn find_by_user<'a>(&'a self, user: &'a User) -> GatewayFuture<'a, Vec<Organization>> {
        Box::pin(async move {
            let memberships = self.database.organization_users.rows()?;
            let mut organizations: Vec<_> = self
                .database
                .organizations
                .rows()?
                .into_values()
                .filter(|organization| memberships.contains_key(&(organization.id, user.id)))
                .collect();
            organizations.sort_by_key(|organization| organization.name().to_lowercase());

            Ok(organizations)
        })
    }

    fn find_by_organization<'a>(
        &'a self,
        organization: &'a Organization,
    ) -> GatewayFuture<'a, Vec<OrganizationUser>> {
        Box::pin(async move {
            let mut memberships = Vec::new();
            for (organization_id, user_id) in self.database.organization_users.rows()?.into_keys() {
                if organization_id == organization.id {
                    memberships.extend(self.membership(organization_id, user_id)?);
                }
            }
            memberships.sort_by(|left, right| left.user.username().cmp(right.user.username()));

            Ok(memberships)
        })
    }

    fn find_one_by_organization_and_user<'a>(
        &'a self,
        organization: &'a Organization,
        user: &'a User,
    ) -> GatewayFuture<'a, Option<OrganizationUser>> {
        Box::pin(async move { self.membership(organization.id, user.id) })
    }

    fn find_by_project<'a>(
        &'a self,
        project: &'a Project,
    ) -> GatewayFuture<'a, Vec<OrganizationUser>> {
        Box::pin(async move {
            let organization_id = self
                .database
                .projects
                .rows()?
                .remove(&project.id)
                .and_then(|project| project.organization_id);
            let mut memberships = Vec::new();
            for (membership_organization_id, user_id) in
                self.database.organization_users.rows()?.into_keys()
            {
                if Some(membership_organization_id) == organization_id {
                    memberships.extend(self.membership(membership_organization_id, user_id)?);
                }
            }
            memberships.sort_by(|left, right| left.user.username().cmp(right.user.username()));

            Ok(memberships)
        })
    }

    fn find_one_by_project_and_user<'a>(
        &'a self,
        project: &'a Project,
        user: &'a User,
    ) -> GatewayFuture<'a, Option<OrganizationUser>> {
        Box::pin(async move {
            let organization_id = self
                .database
                .projects
                .rows()?
                .remove(&project.id)
                .and_then(|project| project.organization_id);

            match organization_id {
                Some(organization_id) => Ok(self.membership(organization_id, user.id)?),
                None => Ok(None),
            }
        })
    }

    fn save<'a>(&'a self, organization_user: &'a OrganizationUser) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let mut organization_users = self.database.organization_users.lock()?;
            let key = (organization_user.organization.id, organization_user.user.id);

            if organization_users.contains_key(&key) {
                return Err(UserAlreadyPartOfOrganizationError.into());
            }

            organization_users.insert(
                key,
                OrganizationUserRecord {
                    permissions: organization_user.permissions.clone(),
                },
            );
            Ok(())
        })
    }

    fn update<'a>(&'a self, organization_user: &'a OrganizationUser) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            self.database.organization_users.lock()?.insert(
                (organization_user.organization.id, organization_user.user.id),
                OrganizationUserRecord {
                    permissions: organization_user.permissions.clone(),
                },
            );

            Ok(())
        })
    }

    fn delete<'a>(&'a self, organization_user: &'a OrganizationUser) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            self.database
                .organization_users
                .lock()?
                .remove(&(organization_user.organization.id, organization_user.user.id));

            Ok(())
        })
    }
}
