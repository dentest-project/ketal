use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FeatureChange {
    pub feature_id: Uuid,
    pub event: String,
    pub author_id: Option<Uuid>,
}

impl FeatureChange {
    pub const DELETION: &'static str = "DeleteFeature";
}
