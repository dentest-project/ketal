use super::{DomainAssociationOutput, DomainPropertyOutput};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DomainEntityOutput {
    pub id: String,
    pub name: String,
    pub description: String,
    pub properties: Vec<DomainPropertyOutput>,
    pub associations: Vec<DomainAssociationOutput>,
    pub target_associations: Vec<DomainAssociationOutput>,
}
