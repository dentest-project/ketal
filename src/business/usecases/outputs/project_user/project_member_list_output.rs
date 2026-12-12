use super::ProjectMemberOutput;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct ProjectMemberListOutput(pub Vec<ProjectMemberOutput>);
