use super::DomainEntitySummaryOutput;
use crate::business::entities::domain_entity::Cardinality;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DomainAssociationOutput {
    pub id: String,
    pub source_entity: DomainEntitySummaryOutput,
    pub source_name: String,
    pub source_cardinality: Cardinality,
    pub source_position: i32,
    pub target_entity: DomainEntitySummaryOutput,
    pub target_name: String,
    pub target_cardinality: Cardinality,
    pub target_position: i32,
    pub description: Option<String>,
}
