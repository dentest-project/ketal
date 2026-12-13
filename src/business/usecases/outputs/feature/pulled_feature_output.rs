use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PulledFeatureOutput {
    pub id: String,
    pub display_path: String,
    pub path: String,
    pub feature: String,
}
