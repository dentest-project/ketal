use crate::business::usecases::inputs::{DomainAssociationInput, DomainPropertyInput};
use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct RemodelDomainEntityInput {
    pub domain_entity_id: Uuid,
    #[transform(trim)]
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    #[validate(each(nested))]
    pub properties: Vec<DomainPropertyInput>,
    #[serde(default)]
    #[validate(each(nested))]
    pub associations: Vec<DomainAssociationInput>,
}
