#![cfg(test)]

use crate::business::{
    entities::{
        organization::{
            Organization,
            organization_gateway::{GatewayFuture, OrganizationGateway},
        },
        project::project_gateway::in_memory_project_gateway::delete_project_records,
    },
    error::OrganizationAlreadyExistsError,
    in_memory_database::InMemoryDatabase,
};
use std::sync::Arc;
use uuid::Uuid;

pub struct InMemoryOrganizationGateway {
    database: Arc<InMemoryDatabase>,
}

impl InMemoryOrganizationGateway {
    pub(crate) fn new(database: Arc<InMemoryDatabase>) -> Self {
        Self { database }
    }

    fn find_one_matching(
        &self,
        matches: impl Fn(&Organization) -> bool + Send,
    ) -> GatewayFuture<'_, Option<Organization>> {
        let organization = self.database.organizations.rows().map(|organizations| {
            organizations
                .into_values()
                .find(|organization| matches(organization))
        });

        Box::pin(async move { Ok(organization?) })
    }
}

impl OrganizationGateway for InMemoryOrganizationGateway {
    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<Organization>> {
        self.find_one_matching(move |organization| organization.id == id)
    }

    fn find_one_by_name<'a>(&'a self, name: &'a str) -> GatewayFuture<'a, Option<Organization>> {
        let name = name.to_lowercase();

        self.find_one_matching(move |organization| organization.name.to_lowercase() == name)
    }

    fn find_one_by_slug<'a>(&'a self, slug: &'a str) -> GatewayFuture<'a, Option<Organization>> {
        self.find_one_matching(move |organization| organization.slug == slug)
    }

    fn save<'a>(&'a self, organization: &'a Organization) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let mut organizations = self.database.organizations.lock()?;

            if organizations.values().any(|existing| {
                existing.slug == organization.slug && existing.id != organization.id
            }) {
                return Err(OrganizationAlreadyExistsError.into());
            }

            organizations.insert(organization.id, organization.clone());
            Ok(())
        })
    }

    fn delete<'a>(&'a self, organization: &'a Organization) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let project_ids: Vec<Uuid> = self
                .database
                .projects
                .rows()?
                .into_iter()
                .filter(|(_, project)| project.organization_id == Some(organization.id))
                .map(|(id, _)| id)
                .collect();
            delete_project_records(&self.database, &project_ids)?;
            self.database
                .organization_users
                .lock()?
                .retain(|(organization_id, _), _| *organization_id != organization.id);
            self.database
                .organization_issue_trackers
                .lock()?
                .retain(|_, tracker| tracker.organization_id != organization.id);
            self.database.organizations.lock()?.remove(&organization.id);

            Ok(())
        })
    }
}
