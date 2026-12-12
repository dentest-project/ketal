use crate::business::usecases::outputs::domain_entity::DomainEntitySummaryOutput;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AssociationSummaryOutput {
    pub id: String,
    pub source_name: String,
    pub target_name: String,
    pub target_entity: DomainEntitySummaryOutput,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FixtureSummaryOutput {
    pub id: String,
    pub name: String,
    pub entity: DomainEntitySummaryOutput,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AssociationValueOutput {
    pub id: String,
    pub association: AssociationSummaryOutput,
    pub target_fixture: FixtureSummaryOutput,
}
