use crate::business::usecases::inputs::{AssociationValueInput, PropertyValueInput};
use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct CreateFixtureInput {
    pub project_id: Uuid,
    pub entity_id: Uuid,
    #[transform(trim)]
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    #[serde(default)]
    pub property_values: Vec<PropertyValueInput>,
    #[serde(default)]
    pub association_values: Vec<AssociationValueInput>,
}
