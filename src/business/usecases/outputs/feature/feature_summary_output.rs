use crate::business::entities::feature::FeatureStatus;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FeatureSummaryOutput {
    pub id: String,
    pub title: String,
    pub slug: String,
    pub status: FeatureStatus,
}
