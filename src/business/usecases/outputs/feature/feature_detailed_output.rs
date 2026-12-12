use crate::business::{
    entities::feature::FeatureStatus, usecases::outputs::path::PathListItemOutput,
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
}
