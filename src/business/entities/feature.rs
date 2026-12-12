pub mod feature_builder;
pub mod feature_gateway;
pub mod feature_presenter;

#[cfg(test)]
mod feature_test_stub;

pub use feature_builder::FeatureBuilder;

use super::path::Path;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

const DEFAULT_DESCRIPTION: &str = "As an <actor>\nI want to <action>\nSo that <consequence>";

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FeatureStatus {
    Draft,
    ReadyToDev,
    Live,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Feature {
    pub(super) id: Uuid,
    folder: Path,
    title: String,
    slug: String,
    description: String,
    summary: String,
    status: FeatureStatus,
}
