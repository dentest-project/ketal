use super::{AssociationValueOutput, PropertyValueOutput};
use crate::business::usecases::outputs::domain_entity::DomainEntitySummaryOutput;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DomainFixtureOutput {
    pub id: String,
    pub name: String,
    pub entity: DomainEntitySummaryOutput,
    pub property_values: Vec<PropertyValueOutput>,
    pub association_values: Vec<AssociationValueOutput>,
}
