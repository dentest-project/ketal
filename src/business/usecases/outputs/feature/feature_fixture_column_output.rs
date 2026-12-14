use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FeatureFixtureColumnOutput {
    pub id: String,
    pub name: String,
}
