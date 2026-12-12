use super::Feature;
use crate::business::usecases::outputs::feature::{FeatureDetailedOutput, FeatureSummaryOutput};

impl From<&Feature> for FeatureSummaryOutput {
    fn from(feature: &Feature) -> Self {
        Self {
            id: feature.id.to_string(),
            title: feature.title.clone(),
            slug: feature.slug.clone(),
            status: feature.status,
        }
    }
}

impl From<&Feature> for FeatureDetailedOutput {
    fn from(feature: &Feature) -> Self {
        Self {
            id: feature.id.to_string(),
            title: feature.title.clone(),
            slug: feature.slug.clone(),
            status: feature.status,
            description: feature.description.clone(),
            folder: (&feature.folder).into(),
        }
    }
}
