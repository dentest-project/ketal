use crate::business::entities::domain_entity::{ConstraintKind, StringFormat};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PropertyConstraintOutput {
    pub id: String,
    pub kind: ConstraintKind,
    pub string_value: Option<String>,
    pub integer_value: Option<i32>,
    pub decimal_value: Option<String>,
    pub format: Option<StringFormat>,
}
