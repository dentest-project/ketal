#![cfg(test)]

use crate::business::{
    entities::{
        organization::Organization,
        organization_issue_tracker::{
            IssueTracker, OrganizationIssueTracker,
            organization_issue_tracker_gateway::{
                GatewayFuture, OrganizationIssueTrackerGateway,
                OrganizationIssueTrackerGatewayError,
            },
        },
    },
    error::UnexpectedError,
    in_memory_database::InMemoryDatabase,
};
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone)]
pub(crate) struct OrganizationIssueTrackerRecord {
    pub(crate) organization_id: Uuid,
    issue_tracker: IssueTracker,
    api_url: String,
    user_identifier: String,
    access_token: String,
}

pub struct InMemoryOrganizationIssueTrackerGateway {
    database: Arc<InMemoryDatabase>,
}

impl InMemoryOrganizationIssueTrackerGateway {
    pub(crate) fn new(database: Arc<InMemoryDatabase>) -> Self {
        Self { database }
    }

    fn trackers(
        &self,
        matches: impl Fn(&OrganizationIssueTrackerRecord) -> bool,
    ) -> Result<Vec<OrganizationIssueTracker>, OrganizationIssueTrackerGatewayError> {
        let organizations = self.database.organizations.rows()?;
        let mut trackers = self
            .database
            .organization_issue_trackers
            .rows()?
            .into_iter()
            .filter(|(_, record)| matches(record))
            .map(|(id, record)| {
                Ok(OrganizationIssueTracker {
                    id,
                    organization: organizations
                        .get(&record.organization_id)
                        .cloned()
                        .ok_or(UnexpectedError)?,
                    issue_tracker: record.issue_tracker,
                    api_url: record.api_url,
                    user_identifier: record.user_identifier,
                    access_token: record.access_token,
                })
            })
            .collect::<Result<Vec<_>, OrganizationIssueTrackerGatewayError>>()?;
        trackers.sort_by_key(|tracker| tracker.issue_tracker);

        Ok(trackers)
    }
}

impl OrganizationIssueTrackerGateway for InMemoryOrganizationIssueTrackerGateway {
    fn find_one_by_organization_and_issue_tracker<'a>(
        &'a self,
        organization: &'a Organization,
        issue_tracker: IssueTracker,
    ) -> GatewayFuture<'a, Option<OrganizationIssueTracker>> {
        Box::pin(async move {
            Ok(self
                .trackers(|record| {
                    record.organization_id == organization.id
                        && record.issue_tracker == issue_tracker
                })?
                .into_iter()
                .next())
        })
    }

    fn find_by_organization<'a>(
        &'a self,
        organization: &'a Organization,
    ) -> GatewayFuture<'a, Vec<OrganizationIssueTracker>> {
        Box::pin(async move { self.trackers(|record| record.organization_id == organization.id) })
    }

    fn save<'a>(&'a self, tracker: &'a OrganizationIssueTracker) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            self.database.organization_issue_trackers.lock()?.insert(
                tracker.id,
                OrganizationIssueTrackerRecord {
                    organization_id: tracker.organization.id,
                    issue_tracker: tracker.issue_tracker,
                    api_url: tracker.api_url.clone(),
                    user_identifier: tracker.user_identifier.clone(),
                    access_token: tracker.access_token.clone(),
                },
            );

            Ok(())
        })
    }

    fn delete<'a>(&'a self, tracker: &'a OrganizationIssueTracker) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            self.database
                .organization_issue_trackers
                .lock()?
                .remove(&tracker.id);

            Ok(())
        })
    }
}
