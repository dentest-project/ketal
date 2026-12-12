use super::{IssueTracker, OrganizationIssueTracker};
use crate::business::{RelationshipBuilder, entities::organization::Organization};
use uuid::Uuid;

pub struct OrganizationIssueTrackerBuilder {
    entity: OrganizationIssueTracker,
}

impl OrganizationIssueTrackerBuilder {
    pub fn reachable_at(mut self, api_url: String) -> Self {
        self.entity.api_url = api_url;
        self
    }

    pub fn authenticated_as(mut self, user_identifier: String, access_token: String) -> Self {
        self.entity.user_identifier = user_identifier;
        self.entity.access_token = access_token;
        self
    }
}

impl RelationshipBuilder<OrganizationIssueTracker, Organization, IssueTracker>
    for OrganizationIssueTrackerBuilder
{
    fn between(organization: &Organization, issue_tracker: &IssueTracker) -> Self {
        Self {
            entity: OrganizationIssueTracker {
                id: Uuid::new_v4(),
                organization: organization.clone(),
                issue_tracker: *issue_tracker,
                api_url: String::new(),
                user_identifier: String::new(),
                access_token: String::new(),
            },
        }
    }

    fn build(self) -> OrganizationIssueTracker {
        self.entity
    }
}
