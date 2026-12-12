use super::DomainEntityOutput;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct DomainEntityListOutput(pub Vec<DomainEntityOutput>);
