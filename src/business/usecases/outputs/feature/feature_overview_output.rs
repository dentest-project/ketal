use crate::business::{
    entities::feature::FeatureStatus, usecases::outputs::path::PathListItemOutput,
};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FeatureOverviewOutput {
    pub id: String,
    pub title: String,
    pub slug: String,
    pub status: FeatureStatus,
    pub folder: PathListItemOutput,
    pub scenarios: usize,
    pub fixtures: usize,
}
