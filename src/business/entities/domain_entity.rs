pub mod domain_entity_builder;
pub mod domain_entity_gateway;
pub mod domain_entity_presenter;
pub mod temporal;

#[cfg(test)]
mod domain_entity_test_stub;

pub use domain_entity_builder::{
    DomainAssociationBuilder, DomainEntityBuilder, DomainPropertyBuilder, PropertyConstraintBuilder,
};

pub mod domain_association;
pub mod domain_property;
pub mod property_constraint;
pub use domain_association::DomainAssociation;
pub use domain_property::DomainProperty;
pub use property_constraint::PropertyConstraint;

use super::{project::Project, step::FixtureElement};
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

impl DomainEntity {
    pub(crate) fn belongs_to(&self, project: &Project) -> bool {
        self.project.id == project.id
    }

    pub(crate) fn holds(&self, element: &FixtureElement, entities: &[DomainEntity]) -> bool {
        if self.id != element.entity_id {
            return false;
        }
        let Some(target_property_id) = element.target_property_id else {
            return self.property(element.member_id).is_some()
                || self.association(element.member_id).is_some();
        };

        self.association(element.member_id)
            .is_some_and(|association| {
                entities.iter().any(|target| {
                    target.id == association.target_entity_id
                        && target.property(target_property_id).is_some()
                })
            })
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
