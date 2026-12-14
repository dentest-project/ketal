use super::{FeatureFixtureColumnOutput, FeatureFixtureOutput};
use crate::business::usecases::outputs::domain_entity::DomainEntitySummaryOutput;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FeatureFixtureTableOutput {
    pub entity: DomainEntitySummaryOutput,
    pub sentence: String,
    pub columns: Vec<FeatureFixtureColumnOutput>,
    pub fixtures: Vec<FeatureFixtureOutput>,
}
