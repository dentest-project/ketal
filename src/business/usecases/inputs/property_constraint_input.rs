use crate::business::{
    EntityBuilder,
    entities::domain_entity::{
        ConstraintKind, PropertyConstraint, PropertyConstraintBuilder, StringFormat,
    },
};
use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct PropertyConstraintInput {
    #[serde(default)]
    pub id: Option<Uuid>,
    pub kind: ConstraintKind,
    #[serde(default)]
    pub string_value: Option<String>,
    #[serde(default)]
    pub integer_value: Option<i32>,
    #[serde(default)]
    pub decimal_value: Option<String>,
    #[serde(default)]
    pub format: Option<StringFormat>,
}

impl PropertyConstraintInput {
    pub(crate) fn into_constraint(self) -> PropertyConstraint {
        PropertyConstraintBuilder::init()
            .identified_by(self.id)
            .of_kind(self.kind)
            .with_string_value(self.string_value)
            .with_integer_value(self.integer_value)
            .with_decimal_value(self.decimal_value)
            .with_format(self.format)
            .build()
    }
}
