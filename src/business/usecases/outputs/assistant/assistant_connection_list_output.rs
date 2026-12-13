use super::AssistantConnectionOutput;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AssistantConnectionListOutput(pub Vec<AssistantConnectionOutput>);
