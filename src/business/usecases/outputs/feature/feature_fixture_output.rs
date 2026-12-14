use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FeatureFixtureOutput {
    pub id: String,
    pub name: String,
    pub values: Vec<String>,
}
