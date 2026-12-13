use super::{
    CONSTRAINT_NOT_ALLOWED, ConstraintKind, Payload, PropertyType, StringFormat,
    UNEXPECTED_PAYLOAD, temporal,
};
use std::cmp::Ordering;
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PropertyConstraint {
    pub(in crate::business::entities) id: Uuid,
    pub(in crate::business::entities) kind: ConstraintKind,
    pub(in crate::business::entities) string_value: Option<String>,
    pub(in crate::business::entities) integer_value: Option<i32>,
    pub(in crate::business::entities) decimal_value: Option<String>,
    pub(in crate::business::entities) format: Option<StringFormat>,
}

impl PropertyConstraint {
    pub(in crate::business::entities) fn compare_by_kind(&self, other: &Self) -> Ordering {
        self.kind.cmp(&other.kind)
    }

    pub(in crate::business::entities) fn kept_or_renewed(
        mut self,
        existing: &[PropertyConstraint],
    ) -> Self {
        if !existing.iter().any(|constraint| constraint.id == self.id) {
            self.id = Uuid::new_v4();
        }
        self
    }

    pub(in crate::business::entities) fn violation_for(
        &self,
        property_type: PropertyType,
    ) -> Option<(&'static str, String)> {
        let textual = matches!(property_type, PropertyType::String | PropertyType::Text);
        let expected = match self.kind {
            ConstraintKind::Format if textual => Payload::Format,
            ConstraintKind::Pattern if textual => Payload::String,
            ConstraintKind::MinLength | ConstraintKind::MaxLength if textual => Payload::Integer,
            ConstraintKind::Precision | ConstraintKind::Scale
                if property_type == PropertyType::Decimal =>
            {
                Payload::Integer
            }
            ConstraintKind::Min | ConstraintKind::Max => match property_type {
                PropertyType::Integer => Payload::Integer,
                PropertyType::Decimal => Payload::Decimal,
                PropertyType::Date | PropertyType::Datetime | PropertyType::Time => Payload::String,
                _ => return Some((".kind", CONSTRAINT_NOT_ALLOWED.to_owned())),
            },
            _ => return Some((".kind", CONSTRAINT_NOT_ALLOWED.to_owned())),
        };

        if !self.carries_only(expected) {
            return Some(("", UNEXPECTED_PAYLOAD.to_owned()));
        }
        if expected == Payload::Decimal
            && !self
                .decimal_value
                .as_deref()
                .is_some_and(temporal::is_storable_decimal)
        {
            return Some(("", UNEXPECTED_PAYLOAD.to_owned()));
        }
        if expected == Payload::String
            && self.kind != ConstraintKind::Pattern
            && !self
                .string_value
                .as_deref()
                .is_some_and(|value| temporal::is_valid(property_type, value))
        {
            return Some((
                ".stringValue",
                format!(
                    "This constraint value is not a valid {}.",
                    temporal::name_of(property_type)
                ),
            ));
        }

        None
    }

    fn carries_only(&self, payload: Payload) -> bool {
        [
            (Payload::String, self.string_value.is_some()),
            (Payload::Integer, self.integer_value.is_some()),
            (Payload::Decimal, self.decimal_value.is_some()),
            (Payload::Format, self.format.is_some()),
        ]
        .into_iter()
        .all(|(slot, filled)| filled == (slot == payload))
    }
}
