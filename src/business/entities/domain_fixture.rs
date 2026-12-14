pub mod domain_fixture_builder;
pub mod domain_fixture_gateway;
pub mod domain_fixture_presenter;
mod value_checks;

#[cfg(test)]
mod domain_fixture_test_stub;

pub use domain_fixture_builder::{
    AssociationValueBuilder, DomainFixtureBuilder, PropertyValueBuilder,
};

pub mod association_value;
pub mod property_value;
pub use association_value::AssociationValue;
pub use property_value::PropertyValue;

use super::{
    domain_entity::{Cardinality, DomainEntity},
    project::Project,
};
use crate::business::error::{
    DomainFixtureNotFoundError, DomainFixtureUsedByAnotherFixtureError, DomainViolation,
    IncompatibleDomainSchemaError, InvalidDomainFixtureError,
};
use std::{cmp::Ordering, collections::HashMap};
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DomainFixture {
    pub(super) id: Uuid,
    pub(super) project: Project,
    pub(super) entity_id: Uuid,
    pub(super) name: String,
    pub(super) property_values: Vec<PropertyValue>,
    pub(super) association_values: Vec<AssociationValue>,
}

impl DomainFixture {
    pub(crate) fn chosen_among(
        available: &[DomainFixture],
        id: Uuid,
    ) -> Result<DomainFixture, DomainFixtureNotFoundError> {
        available
            .iter()
            .find(|fixture| fixture.id == id)
            .cloned()
            .ok_or(DomainFixtureNotFoundError)
    }

    pub(crate) fn linked_among(&self, available: &[DomainFixture]) -> Vec<DomainFixture> {
        let mut needed: Vec<DomainFixture> = Vec::new();
        let mut visited = vec![self.id];
        self.collect_linked(available, &mut visited, &mut needed);

        needed
    }

    fn collect_linked(
        &self,
        available: &[DomainFixture],
        visited: &mut Vec<Uuid>,
        needed: &mut Vec<DomainFixture>,
    ) {
        for value in &self.association_values {
            let target = available
                .iter()
                .find(|fixture| fixture.id == value.target_fixture_id);
            if let Some(target) = target
                && !visited.contains(&target.id)
            {
                visited.push(target.id);
                target.collect_linked(available, visited, needed);
                needed.push(target.clone());
            }
        }
    }

    pub(crate) fn instantiates(&self, entity: &DomainEntity) -> bool {
        self.entity_id == entity.id
    }

    pub(crate) fn ensure_conforms_to(
        &self,
        entity: &DomainEntity,
        entities: &[DomainEntity],
        fixtures: &[DomainFixture],
    ) -> Result<(), InvalidDomainFixtureError> {
        let violations = self.violations_against(entity, entities, fixtures);

        if violations.is_empty() {
            Ok(())
        } else {
            Err(InvalidDomainFixtureError::new(violations))
        }
    }

    pub(crate) fn ensure_is_not_linked_by_another_fixture(
        &self,
        fixtures: &[DomainFixture],
    ) -> Result<(), DomainFixtureUsedByAnotherFixtureError> {
        let linked = fixtures.iter().any(|fixture| {
            fixture.id != self.id
                && fixture
                    .association_values
                    .iter()
                    .any(|value| value.target_fixture_id == self.id)
        });

        if linked {
            Err(DomainFixtureUsedByAnotherFixtureError)
        } else {
            Ok(())
        }
    }

    pub(crate) fn revise(
        &mut self,
        entity: &DomainEntity,
        name: String,
        property_values: Vec<PropertyValue>,
        association_values: Vec<AssociationValue>,
    ) {
        self.entity_id = entity.id;
        self.name = name;
        self.property_values = property_values
            .into_iter()
            .map(|value| value.kept_or_renewed(&self.property_values))
            .collect();
        self.association_values = association_values
            .into_iter()
            .map(|value| value.kept_or_renewed(&self.association_values))
            .collect();
    }

    pub(crate) fn compare_for_listing(&self, other: &Self, entities: &[DomainEntity]) -> Ordering {
        let entity_name = |fixture: &Self| {
            entities
                .iter()
                .find(|entity| fixture.instantiates(entity))
                .map(|entity| entity.name.clone())
        };

        entity_name(self)
            .cmp(&entity_name(other))
            .then_with(|| self.name.cmp(&other.name))
            .then_with(|| self.id.cmp(&other.id))
    }

    fn violations_against(
        &self,
        entity: &DomainEntity,
        entities: &[DomainEntity],
        fixtures: &[DomainFixture],
    ) -> Vec<DomainViolation> {
        let mut violations = self.property_violations(entity);
        violations.extend(self.association_violations(entity, entities, fixtures));

        violations
    }

    fn property_violations(&self, entity: &DomainEntity) -> Vec<DomainViolation> {
        let mut violations = Vec::new();
        let mut assigned: Vec<Uuid> = Vec::new();

        for (index, value) in self.property_values.iter().enumerate() {
            let path = format!("propertyValues[{index}]");
            let Some(property) = entity.property(value.property_id) else {
                violations.push(DomainViolation::at(
                    format!("{path}.property"),
                    format!(
                        "The \"{}\" property is not defined on the instantiated entity.",
                        value.property_name.as_deref().unwrap_or("unknown")
                    ),
                ));
                continue;
            };
            if assigned.contains(&property.id) {
                violations.push(DomainViolation::at(
                    format!("{path}.property"),
                    format!(
                        "The \"{}\" property can only be assigned once per fixture.",
                        property.name
                    ),
                ));
                continue;
            }
            assigned.push(property.id);
            violations.extend(
                value_checks::violations_of(property, value)
                    .into_iter()
                    .map(|message| DomainViolation::at(path.clone(), message)),
            );
        }
        for property in &entity.properties {
            if !property.nullable && !assigned.contains(&property.id) {
                violations.push(DomainViolation::at(
                    "propertyValues",
                    format!("The \"{}\" property requires a value.", property.name),
                ));
            }
        }

        violations
    }

    fn association_violations(
        &self,
        entity: &DomainEntity,
        entities: &[DomainEntity],
        fixtures: &[DomainFixture],
    ) -> Vec<DomainViolation> {
        let mut violations = Vec::new();
        let mut links: HashMap<Uuid, Vec<&DomainFixture>> = HashMap::new();

        for (index, value) in self.association_values.iter().enumerate() {
            let path = format!("associationValues[{index}]");
            let Some(association) = entity.association(value.association_id) else {
                violations.push(DomainViolation::at(
                    format!("{path}.association"),
                    format!(
                        "The \"{}\" association is not defined on the instantiated entity.",
                        value.association_name.as_deref().unwrap_or("unknown")
                    ),
                ));
                continue;
            };
            let Some(target) = fixtures
                .iter()
                .find(|fixture| fixture.id == value.target_fixture_id)
            else {
                violations.push(DomainViolation::at(
                    format!("{path}.targetFixture"),
                    "Fixture associations can only target fixtures from the same project.",
                ));
                continue;
            };
            if target.entity_id != association.target_entity_id {
                let target_entity = std::iter::once(entity)
                    .chain(entities)
                    .find(|candidate| candidate.id == association.target_entity_id)
                    .map_or("unknown", |candidate| candidate.name.as_str());
                violations.push(DomainViolation::at(
                    format!("{path}.targetFixture"),
                    format!(
                        "The \"{}\" association can only target fixtures of \"{target_entity}\".",
                        association.source_name
                    ),
                ));
                continue;
            }
            let targets = links.entry(association.id).or_default();
            if targets.iter().any(|linked| linked.id == target.id) {
                violations.push(DomainViolation::at(
                    format!("{path}.targetFixture"),
                    format!(
                        "The \"{}\" association can only link the same target fixture once.",
                        association.source_name
                    ),
                ));
                continue;
            }
            targets.push(target);
        }

        for association in &entity.associations {
            let count = links.get(&association.id).map_or(0, Vec::len);
            let message = match association.source_cardinality {
                Cardinality::One if count != 1 => "requires exactly one target fixture",
                Cardinality::EventuallyOne if count > 1 => "can target at most one fixture",
                _ => continue,
            };
            violations.push(DomainViolation::at(
                "associationValues",
                format!("The \"{}\" association {message}.", association.source_name),
            ));
        }

        for association in &entity.associations {
            if association.target_cardinality == Cardinality::Many {
                continue;
            }
            for target in links.get(&association.id).into_iter().flatten() {
                let linked_elsewhere = fixtures.iter().any(|fixture| {
                    fixture.id != self.id
                        && fixture.association_values.iter().any(|value| {
                            value.association_id == association.id
                                && value.target_fixture_id == target.id
                        })
                });
                if linked_elsewhere {
                    violations.push(DomainViolation::at(
                        "associationValues",
                        format!(
                            "The \"{}\" association cannot link more than one source fixture to \"{}\".",
                            association.source_name, target.name
                        ),
                    ));
                }
            }
        }

        violations
    }
}

impl DomainEntity {
    pub(crate) fn ensure_fixtures_still_conform(
        &self,
        entities: &[DomainEntity],
        fixtures: &[DomainFixture],
    ) -> Result<(), IncompatibleDomainSchemaError> {
        for fixture in fixtures.iter().filter(|fixture| fixture.instantiates(self)) {
            let violations = fixture.violations_against(self, entities, fixtures);
            if !violations.is_empty() {
                return Err(IncompatibleDomainSchemaError::new(
                    fixture.name.clone(),
                    violations,
                ));
            }
        }

        Ok(())
    }
}
