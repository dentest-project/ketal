pub mod domain_entity_builder;
pub mod domain_entity_gateway;
pub mod domain_entity_presenter;
pub mod temporal;

#[cfg(test)]
mod domain_entity_test_stub;

pub use domain_entity_builder::{
    DomainAssociationBuilder, DomainEntityBuilder, DomainPropertyBuilder, PropertyConstraintBuilder,
};

use super::project::Project;
use crate::business::error::{DomainViolation, InvalidDomainEntityError};
use serde::{Deserialize, Serialize};
use std::{cmp::Ordering, collections::HashSet};
use uuid::Uuid;

const MEMBER_NAME_TAKEN: &str = "A member name must be unique within a domain entity.";
const FOREIGN_TARGET: &str = "A domain association must link entities from the same project.";
const DUPLICATE_CONSTRAINT: &str = "A constraint kind can only be used once on the same property.";
const CONSTRAINT_NOT_ALLOWED: &str =
    "This constraint is not allowed for the selected property type.";
const UNEXPECTED_PAYLOAD: &str = "This constraint expects a different value payload.";
const INCONSISTENT_CONSTRAINTS: &str = "The property constraints are inconsistent.";

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PropertyType {
    Boolean,
    Date,
    Datetime,
    Decimal,
    Integer,
    String,
    Text,
    Time,
    Uuid,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ConstraintKind {
    Format,
    Max,
    MaxLength,
    Min,
    MinLength,
    Pattern,
    Precision,
    Scale,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StringFormat {
    CountryCode,
    Email,
    Ipv4,
    Ipv6,
    Phone,
    Slug,
    Uri,
    Url,
    Uuid,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Cardinality {
    EventuallyOne,
    Many,
    One,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Payload {
    String,
    Integer,
    Decimal,
    Format,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DomainEntity {
    pub(super) id: Uuid,
    pub(super) project: Project,
    pub(super) name: String,
    pub(super) description: String,
    pub(super) properties: Vec<DomainProperty>,
    pub(super) associations: Vec<DomainAssociation>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DomainProperty {
    pub(super) id: Uuid,
    pub(super) name: String,
    pub(super) description: String,
    pub(super) position: i32,
    pub(super) kind: PropertyType,
    pub(super) nullable: bool,
    pub(super) constraints: Vec<PropertyConstraint>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PropertyConstraint {
    pub(super) id: Uuid,
    pub(super) kind: ConstraintKind,
    pub(super) string_value: Option<String>,
    pub(super) integer_value: Option<i32>,
    pub(super) decimal_value: Option<String>,
    pub(super) format: Option<StringFormat>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DomainAssociation {
    pub(super) id: Uuid,
    pub(super) source_name: String,
    pub(super) source_cardinality: Cardinality,
    pub(super) source_position: i32,
    pub(super) target_entity_id: Uuid,
    pub(super) target_name: String,
    pub(super) target_cardinality: Cardinality,
    pub(super) target_position: i32,
    pub(super) description: Option<String>,
}

impl DomainEntity {
    pub(crate) fn belongs_to(&self, project: &Project) -> bool {
        self.project.id == project.id
    }

    pub(crate) fn ensure_is_well_formed(
        &self,
        project_entities: &[DomainEntity],
    ) -> Result<(), InvalidDomainEntityError> {
        let mut violations = Vec::new();
        let mut member_names = HashSet::new();

        for (index, property) in self.properties.iter().enumerate() {
            if !member_names.insert(property.name.as_str()) {
                violations.push(DomainViolation::at(
                    format!("properties[{index}].name"),
                    MEMBER_NAME_TAKEN,
                ));
            }
            violations.extend(property.constraint_violations(index));
        }
        for (index, association) in self.associations.iter().enumerate() {
            if !member_names.insert(association.source_name.as_str()) {
                violations.push(DomainViolation::at(
                    format!("associations[{index}].sourceName"),
                    MEMBER_NAME_TAKEN,
                ));
            }
            let targets_the_project = project_entities.iter().any(|entity| {
                entity.id == association.target_entity_id && entity.belongs_to(&self.project)
            });
            if !targets_the_project {
                violations.push(DomainViolation::at(
                    format!("associations[{index}].targetEntity"),
                    FOREIGN_TARGET,
                ));
            }
        }

        if violations.is_empty() {
            Ok(())
        } else {
            Err(InvalidDomainEntityError::new(violations))
        }
    }

    pub(crate) fn remodel(
        &mut self,
        name: String,
        description: String,
        properties: Vec<DomainProperty>,
        associations: Vec<DomainAssociation>,
    ) {
        self.name = name;
        self.description = description;
        self.properties = properties
            .into_iter()
            .map(|property| property.kept_or_renewed(&self.properties))
            .collect();
        self.associations = associations
            .into_iter()
            .map(|association| association.kept_or_renewed(&self.associations))
            .collect();
    }

    pub(crate) fn compare_for_listing(&self, other: &Self) -> Ordering {
        self.name
            .cmp(&other.name)
            .then_with(|| self.id.cmp(&other.id))
    }

    pub(super) fn property(&self, id: Uuid) -> Option<&DomainProperty> {
        self.properties.iter().find(|property| property.id == id)
    }

    pub(super) fn association(&self, id: Uuid) -> Option<&DomainAssociation> {
        self.associations
            .iter()
            .find(|association| association.id == id)
    }
}

impl DomainProperty {
    pub(super) fn compare_by_position(&self, other: &Self) -> Ordering {
        (self.position, &self.name).cmp(&(other.position, &other.name))
    }

    fn kept_or_renewed(mut self, existing: &[DomainProperty]) -> Self {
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

    fn constraint_violations(&self, index: usize) -> Vec<DomainViolation> {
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

    fn constraints_are_consistent(&self, constraints: &[&PropertyConstraint]) -> bool {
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

    fn bounds_fit(&self, min: &PropertyConstraint, max: &PropertyConstraint) -> bool {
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

impl PropertyConstraint {
    pub(super) fn compare_by_kind(&self, other: &Self) -> Ordering {
        self.kind.cmp(&other.kind)
    }

    fn kept_or_renewed(mut self, existing: &[PropertyConstraint]) -> Self {
        if !existing.iter().any(|constraint| constraint.id == self.id) {
            self.id = Uuid::new_v4();
        }
        self
    }

    fn violation_for(&self, property_type: PropertyType) -> Option<(&'static str, String)> {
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

impl DomainAssociation {
    pub(super) fn compare_by_source_position(&self, other: &Self) -> Ordering {
        (self.source_position, &self.source_name).cmp(&(other.source_position, &other.source_name))
    }

    pub(super) fn compare_by_target_position(&self, other: &Self) -> Ordering {
        (self.target_position, &self.target_name).cmp(&(other.target_position, &other.target_name))
    }

    fn kept_or_renewed(mut self, existing: &[DomainAssociation]) -> Self {
        if !existing.iter().any(|association| association.id == self.id) {
            self.id = Uuid::new_v4();
        }
        self
    }
}
