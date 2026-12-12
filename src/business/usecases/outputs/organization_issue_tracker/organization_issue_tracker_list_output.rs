use super::OrganizationIssueTrackerOutput;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct OrganizationIssueTrackerListOutput(pub Vec<OrganizationIssueTrackerOutput>);
