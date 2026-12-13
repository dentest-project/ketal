use super::{ClientFuture, IssueTrackerClient};
use crate::business::{
    entities::{
        feature::{Feature, FeatureIssue, FeatureWriting},
        organization_issue_tracker::OrganizationIssueTracker,
    },
    error::IssueSynchronizationFailedError,
};
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

const PLACEHOLDER: &str = "__REPLACE__";

static ISSUE_LINK: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"https://.+/browse/([A-Z0-9-]+)").ok());
static DENTEST_PANELS: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?s)\{panel:bgColor=#[a-f0-9]{6}\}.+\{panel\}\n*").ok());

#[derive(Clone, Default)]
pub struct JiraIssueTrackerClient {
    http: reqwest::Client,
}

impl JiraIssueTrackerClient {
    pub fn new() -> Self {
        Self::default()
    }

    async fn current_description(
        &self,
        tracker: &OrganizationIssueTracker,
        url: &str,
    ) -> Result<String, IssueSynchronizationFailedError> {
        let issue: Value = self
            .http
            .get(url)
            .basic_auth(&tracker.user_identifier, Some(&tracker.access_token))
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|_| IssueSynchronizationFailedError)?
            .json()
            .await
            .map_err(|_| IssueSynchronizationFailedError)?;

        Ok(issue
            .pointer("/fields/description")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned())
    }
}

impl IssueTrackerClient for JiraIssueTrackerClient {
    fn synchronize<'a>(
        &'a self,
        tracker: &'a OrganizationIssueTracker,
        issue: &'a FeatureIssue,
        feature: &'a Feature,
    ) -> ClientFuture<'a> {
        Box::pin(async move {
            let url = format!(
                "{}/rest/api/latest/issue/{}",
                tracker.api_url.trim_end_matches('/'),
                issue_key_of(&issue.link)
            );
            let previous = self.current_description(tracker, &url).await?;
            let description = without_dentest_panels(&previous).replace(
                PLACEHOLDER,
                &feature.written_as(&FeatureWriting::JiraPanels),
            );

            self.http
                .put(&url)
                .basic_auth(&tracker.user_identifier, Some(&tracker.access_token))
                .json(&json!({ "fields": { "description": description } }))
                .send()
                .await
                .and_then(reqwest::Response::error_for_status)
                .map(|_| ())
                .map_err(|_| IssueSynchronizationFailedError)
        })
    }
}

fn issue_key_of(link: &str) -> String {
    match ISSUE_LINK.as_ref() {
        Some(pattern) => pattern.replace(link, "$1").into_owned(),
        None => link.to_owned(),
    }
}

fn without_dentest_panels(description: &str) -> String {
    let cleaned = match DENTEST_PANELS.as_ref() {
        Some(pattern) => pattern.replace(description, PLACEHOLDER).into_owned(),
        None => description.to_owned(),
    };

    if cleaned.contains(PLACEHOLDER) {
        cleaned
    } else {
        format!("{cleaned}\n\n{PLACEHOLDER}")
    }
}
