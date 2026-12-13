#![cfg(test)]

use super::{ClientFuture, IssueTrackerClient};
use crate::business::entities::{
    feature::{Feature, FeatureIssue, FeatureWriting},
    organization_issue_tracker::OrganizationIssueTracker,
};
use std::{collections::HashMap, sync::Mutex};

#[derive(Default)]
pub(crate) struct FakeIssueTrackerClient {
    descriptions: Mutex<HashMap<String, String>>,
}

impl FakeIssueTrackerClient {
    pub(crate) fn description_of(&self, link: &str) -> Option<String> {
        self.descriptions
            .lock()
            .ok()
            .and_then(|descriptions| descriptions.get(link).cloned())
    }
}

impl IssueTrackerClient for FakeIssueTrackerClient {
    fn synchronize<'a>(
        &'a self,
        _tracker: &'a OrganizationIssueTracker,
        issue: &'a FeatureIssue,
        feature: &'a Feature,
    ) -> ClientFuture<'a> {
        Box::pin(async move {
            if let Ok(mut descriptions) = self.descriptions.lock() {
                descriptions.insert(
                    issue.link.clone(),
                    feature.written_as(&FeatureWriting::JiraPanels),
                );
            }

            Ok(())
        })
    }
}
