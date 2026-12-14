#![cfg(test)]

use crate::business::{
    entities::{
        access_token::AccessToken,
        assistant::Assistant,
        assistant_authorization_code::AssistantAuthorizationCode,
        assistant_authorization_request::AssistantAuthorizationRequest,
        assistant_connection::AssistantConnection,
        domain_entity::domain_entity_gateway::in_memory_domain_entity_gateway::DomainEntityRecord,
        domain_fixture::domain_fixture_gateway::in_memory_domain_fixture_gateway::DomainFixtureRecord,
        feature::{FeatureEvent, feature_gateway::in_memory_feature_gateway::FeatureRecord},
        organization::Organization,
        organization_issue_tracker::organization_issue_tracker_gateway::in_memory_organization_issue_tracker_gateway::OrganizationIssueTrackerRecord,
        organization_user::organization_user_gateway::in_memory_organization_user_gateway::OrganizationUserRecord,
        path::path_gateway::in_memory_path_gateway::PathRecord,
        project::project_gateway::in_memory_project_gateway::ProjectRecord,
        project_user::project_user_gateway::in_memory_project_user_gateway::ProjectUserRecord,
        step::step_gateway::in_memory_step_gateway::StepRecord,
        tag::tag_gateway::in_memory_tag_gateway::TagRecord,
        user::User,
    },
    error::GatewayError,
};
use std::{
    collections::BTreeMap,
    sync::{Mutex, MutexGuard},
};
use uuid::Uuid;

pub(crate) struct Table<K, V>(Mutex<BTreeMap<K, V>>);

impl<K, V> Default for Table<K, V> {
    fn default() -> Self {
        Self(Mutex::new(BTreeMap::new()))
    }
}

impl<K: Clone + Ord, V: Clone> Table<K, V> {
    pub(crate) fn lock(&self) -> Result<MutexGuard<'_, BTreeMap<K, V>>, GatewayError> {
        self.0
            .lock()
            .map_err(|error| GatewayError::new(error.to_string()))
    }

    pub(crate) fn rows(&self) -> Result<BTreeMap<K, V>, GatewayError> {
        Ok(self.lock()?.clone())
    }
}

#[derive(Default)]
pub(crate) struct InMemoryDatabase {
    pub(crate) users: Table<Uuid, User>,
    pub(crate) access_tokens: Table<Uuid, AccessToken>,
    pub(crate) assistants: Table<String, Assistant>,
    pub(crate) assistant_authorization_requests: Table<Uuid, AssistantAuthorizationRequest>,
    pub(crate) assistant_authorization_codes: Table<Uuid, AssistantAuthorizationCode>,
    pub(crate) assistant_connections: Table<Uuid, AssistantConnection>,
    pub(crate) organizations: Table<Uuid, Organization>,
    pub(crate) organization_users: Table<(Uuid, Uuid), OrganizationUserRecord>,
    pub(crate) organization_issue_trackers: Table<Uuid, OrganizationIssueTrackerRecord>,
    pub(crate) projects: Table<Uuid, ProjectRecord>,
    pub(crate) project_users: Table<(Uuid, Uuid), ProjectUserRecord>,
    pub(crate) paths: Table<Uuid, PathRecord>,
    pub(crate) features: Table<Uuid, FeatureRecord>,
    pub(crate) feature_events: Table<Uuid, FeatureEvent>,
    pub(crate) tags: Table<Uuid, TagRecord>,
    pub(crate) steps: Table<Uuid, StepRecord>,
    pub(crate) domain_entities: Table<Uuid, DomainEntityRecord>,
    pub(crate) domain_fixtures: Table<Uuid, DomainFixtureRecord>,
}
