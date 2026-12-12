use crate::business::{
    EntityBuilder,
    entities::domain_entity::{Cardinality, DomainAssociation, DomainAssociationBuilder},
};
use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct DomainAssociationInput {
    #[serde(default)]
    pub id: Option<Uuid>,
    #[transform(trim)]
    #[validate(length(min = 1, max = 100))]
    pub source_name: String,
    pub source_cardinality: Cardinality,
    #[serde(default)]
    #[validate(non_negative)]
    pub source_position: i32,
    pub target_entity_id: Uuid,
    #[transform(trim)]
    #[validate(length(min = 1, max = 100))]
    pub target_name: String,
    pub target_cardinality: Cardinality,
    #[serde(default)]
    #[validate(non_negative)]
    pub target_position: i32,
    #[serde(default)]
    pub description: Option<String>,
}

impl DomainAssociationInput {
    pub(crate) fn into_association(self) -> DomainAssociation {
        DomainAssociationBuilder::init()
            .identified_by(self.id)
            .named(self.source_name, self.target_name)
            .with_cardinalities(self.source_cardinality, self.target_cardinality)
            .at_positions(self.source_position, self.target_position)
            .targeting(self.target_entity_id)
            .with_description(self.description)
            .build()
    }
}
