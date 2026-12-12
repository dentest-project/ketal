use crate::business::{
    EntityBuilder,
    entities::domain_fixture::{AssociationValue, AssociationValueBuilder},
};
use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct AssociationValueInput {
    #[serde(default)]
    pub id: Option<Uuid>,
    pub association_id: Uuid,
    pub target_fixture_id: Uuid,
}

impl AssociationValueInput {
    pub(crate) fn into_value(self) -> AssociationValue {
        AssociationValueBuilder::init()
            .identified_by(self.id)
            .through(self.association_id)
            .targeting(self.target_fixture_id)
            .build()
    }
}
