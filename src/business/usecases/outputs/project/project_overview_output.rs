use crate::business::usecases::outputs::{
    domain_entity::{DomainEntityListOutput, DomainEntityOutput},
    domain_fixture::DomainFixtureListOutput,
    feature::FeatureOverviewOutput,
};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DomainEntityOverviewOutput {
    pub id: String,
    pub name: String,
    pub properties: usize,
    pub fixtures: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ProjectOverviewOutput {
    pub entities: Vec<DomainEntityOverviewOutput>,
    pub features: Vec<FeatureOverviewOutput>,
    pub steps: usize,
}

impl ProjectOverviewOutput {
    pub(crate) fn of(
        domain_model: &DomainEntityListOutput,
        fixtures: &DomainFixtureListOutput,
        features: Vec<FeatureOverviewOutput>,
        steps: usize,
    ) -> Self {
        Self {
            entities: domain_model
                .0
                .iter()
                .map(|entity| DomainEntityOverviewOutput::of(entity, fixtures))
                .collect(),
            features,
            steps,
        }
    }
}

impl DomainEntityOverviewOutput {
    fn of(entity: &DomainEntityOutput, fixtures: &DomainFixtureListOutput) -> Self {
        Self {
            id: entity.id.clone(),
            name: entity.name.clone(),
            properties: entity.properties.len(),
            fixtures: fixtures
                .0
                .iter()
                .filter(|fixture| fixture.entity.id == entity.id)
                .count(),
        }
    }
}
