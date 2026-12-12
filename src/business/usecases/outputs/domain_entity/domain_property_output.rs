use super::PropertyConstraintOutput;
use crate::business::entities::domain_entity::PropertyType;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DomainPropertyOutput {
    pub id: String,
    pub name: String,
    pub description: String,
    pub position: i32,
    #[serde(rename = "type")]
    pub kind: PropertyType,
    pub nullable: bool,
    pub constraints: Vec<PropertyConstraintOutput>,
}
