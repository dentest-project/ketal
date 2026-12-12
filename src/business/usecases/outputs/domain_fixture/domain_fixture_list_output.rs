use super::DomainFixtureOutput;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct DomainFixtureListOutput(pub Vec<DomainFixtureOutput>);
