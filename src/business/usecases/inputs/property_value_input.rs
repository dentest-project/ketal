use crate::business::{
    EntityBuilder,
    entities::domain_fixture::{PropertyValue, PropertyValueBuilder},
};
use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct PropertyValueInput {
    #[serde(default)]
    pub id: Option<Uuid>,
    pub property_id: Uuid,
    #[serde(default)]
    pub string_value: Option<String>,
    #[serde(default)]
    pub integer_value: Option<i32>,
    #[serde(default)]
    pub decimal_value: Option<String>,
    #[serde(default)]
    pub boolean_value: Option<bool>,
}

impl PropertyValueInput {
    pub(crate) fn into_value(self) -> PropertyValue {
        PropertyValueBuilder::init()
            .identified_by(self.id)
            .for_property(self.property_id)
            .with_string_value(self.string_value)
            .with_integer_value(self.integer_value)
            .with_decimal_value(self.decimal_value)
            .with_boolean_value(self.boolean_value)
            .build()
    }
}
