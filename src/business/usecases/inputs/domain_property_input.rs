use super::PropertyConstraintInput;
use crate::business::{
    EntityBuilder,
    entities::domain_entity::{DomainProperty, DomainPropertyBuilder, PropertyType},
};
use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct DomainPropertyInput {
    #[serde(default)]
    pub id: Option<Uuid>,
    #[transform(trim)]
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    #[validate(non_negative)]
    pub position: i32,
    #[serde(rename = "type")]
    pub kind: PropertyType,
    #[serde(default)]
    pub nullable: bool,
    #[serde(default)]
    pub constraints: Vec<PropertyConstraintInput>,
}

impl DomainPropertyInput {
    pub(crate) fn into_property(self) -> DomainProperty {
        DomainPropertyBuilder::init()
            .identified_by(self.id)
            .with_name(self.name)
            .with_description(self.description.unwrap_or_default())
            .at_position(self.position)
            .of_type(self.kind)
            .nullable(self.nullable)
            .with_constraints(
                self.constraints
                    .into_iter()
                    .map(PropertyConstraintInput::into_constraint)
                    .collect(),
            )
            .build()
    }
}
