use super::StepOutput;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct StepListOutput(pub Vec<StepOutput>);
