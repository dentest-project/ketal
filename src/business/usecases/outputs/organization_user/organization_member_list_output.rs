use super::OrganizationMemberOutput;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct OrganizationMemberListOutput(pub Vec<OrganizationMemberOutput>);
