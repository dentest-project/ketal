use super::{
    ConstraintKind, DUPLICATE_CONSTRAINT, INCONSISTENT_CONSTRAINTS, PropertyConstraint,
    PropertyType, temporal,
};
use crate::business::error::DomainViolation;
use std::cmp::Ordering;
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DomainProperty {
    pub(in crate::business::entities) id: Uuid,
    pub(in crate::business::entities) name: String,
    pub(in crate::business::entities) description: String,
    pub(in crate::business::entities) position: i32,
    pub(in crate::business::entities) kind: PropertyType,
    pub(in crate::business::entities) nullable: bool,
    pub(in crate::business::entities) constraints: Vec<PropertyConstraint>,
}

impl DomainProperty {
    pub(in crate::business::entities) fn compare_by_position(&self, other: &Self) -> Ordering {
        (self.position, &self.name).cmp(&(other.position, &other.name))
    }

    pub(in crate::business::entities) fn kept_or_renewed(
        mut self,
        existing: &[DomainProperty],
    ) -> Self {
        match existing.iter().find(|property| property.id == self.id) {
            Some(previous) => {
                self.constraints = self
                    .constraints
                    .into_iter()
                    .map(|constraint| constraint.kept_or_renewed(&previous.constraints))
                    .collect();
            }
            None => {
                self.id = Uuid::new_v4();
                self.constraints = self
                    .constraints
                    .into_iter()
                    .map(|constraint| constraint.kept_or_renewed(&[]))
                    .collect();
            }
        }
        self
    }

    pub(in crate::business::entities) fn constraint_violations(
        &self,
        index: usize,
    ) -> Vec<DomainViolation> {
        let path = format!("properties[{index}].constraints");
        let mut violations = Vec::new();
        let mut kept: Vec<&PropertyConstraint> = Vec::new();

        for (position, constraint) in self.constraints.iter().enumerate() {
            if kept.iter().any(|other| other.kind == constraint.kind) {
                violations.push(DomainViolation::at(
                    format!("{path}[{position}].kind"),
                    DUPLICATE_CONSTRAINT,
                ));
                continue;
            }
            kept.push(constraint);
            if let Some((suffix, message)) = constraint.violation_for(self.kind) {
                violations.push(DomainViolation::at(
                    format!("{path}[{position}]{suffix}"),
                    message,
                ));
            }
        }
        if !self.constraints_are_consistent(&kept) {
            violations.push(DomainViolation::at(path, INCONSISTENT_CONSTRAINTS));
        }

        violations
    }

    pub(in crate::business::entities) fn constraints_are_consistent(
        &self,
        constraints: &[&PropertyConstraint],
    ) -> bool {
        let find = |kind: ConstraintKind| {
            constraints
                .iter()
                .find(|constraint| constraint.kind == kind)
        };
        let lengths_fit = match (
            find(ConstraintKind::MinLength),
            find(ConstraintKind::MaxLength),
        ) {
            (Some(min), Some(max)) => min.integer_value <= max.integer_value,
            _ => true,
        };
        let digits_fit = match (find(ConstraintKind::Precision), find(ConstraintKind::Scale)) {
            (Some(precision), Some(scale)) => scale.integer_value <= precision.integer_value,
            _ => true,
        };
        let bounds_fit = match (find(ConstraintKind::Min), find(ConstraintKind::Max)) {
            (Some(min), Some(max)) => self.bounds_fit(min, max),
            _ => true,
        };

        lengths_fit && digits_fit && bounds_fit
    }

    pub(in crate::business::entities) fn bounds_fit(
        &self,
        min: &PropertyConstraint,
        max: &PropertyConstraint,
    ) -> bool {
        match self.kind {
            PropertyType::Integer => min.integer_value <= max.integer_value,
            PropertyType::Decimal => match (
                min.decimal_value.as_deref().and_then(temporal::decimal),
                max.decimal_value.as_deref().and_then(temporal::decimal),
            ) {
                (Some(min), Some(max)) => min <= max,
                _ => true,
            },
            PropertyType::Date | PropertyType::Time => min.string_value <= max.string_value,
            PropertyType::Datetime => match (
                min.string_value.as_deref().and_then(temporal::datetime),
                max.string_value.as_deref().and_then(temporal::datetime),
            ) {
                (Some(min), Some(max)) => min <= max,
                _ => true,
            },
            _ => true,
        }
    }
}
