use super::{FeatureIssueOutput, ScenarioOutput};
use crate::business::{
    entities::feature::FeatureStatus,
    usecases::outputs::{path::PathListItemOutput, tag::TagOutput},
};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FeatureDetailedOutput {
    pub id: String,
    pub title: String,
    pub slug: String,
    pub status: FeatureStatus,
    pub description: String,
    pub folder: PathListItemOutput,
    pub tags: Vec<TagOutput>,
    pub issues: Vec<FeatureIssueOutput>,
    pub scenarios: Vec<ScenarioOutput>,
}
