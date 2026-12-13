use super::FeatureHistoryEntryOutput;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(transparent)]
pub struct FeatureHistoryOutput(pub Vec<FeatureHistoryEntryOutput>);
