use super::FeatureFixtureElement;
use crate::business::entities::{
    domain_entity::{DomainAssociation, DomainEntity, DomainProperty},
    domain_fixture::{DomainFixture, PropertyValue},
    step::FixtureElement,
};
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeatureFixture {
    pub(super) id: Uuid,
    pub(super) name: String,
    pub(super) entity_id: Uuid,
    pub(super) entity_name: String,
    pub(super) elements: Vec<FeatureFixtureElement>,
}

impl FeatureFixture {
    pub(super) fn showing(
        fixture: &DomainFixture,
        entities: &[DomainEntity],
        fixtures: &[DomainFixture],
    ) -> Option<Self> {
        let entity = entities
            .iter()
            .find(|entity| fixture.instantiates(entity))?;
        let mut properties: Vec<&DomainProperty> = entity.properties.iter().collect();
        properties.sort_by(|left, right| left.compare_by_position(right));
        let mut associations: Vec<&DomainAssociation> = entity.associations.iter().collect();
        associations.sort_by(|left, right| left.compare_by_source_position(right));
        let property_elements = properties
            .into_iter()
            .map(|property| FeatureFixtureElement {
                member_id: property.id,
                name: property.name.clone(),
                value: fixture
                    .property_values
                    .iter()
                    .find(|value| value.property_id == property.id)
                    .map(written)
                    .unwrap_or_default(),
                target_values: Vec::new(),
            });
        let association_elements =
            associations
                .into_iter()
                .map(|association| FeatureFixtureElement {
                    member_id: association.id,
                    name: association.source_name.clone(),
                    value: linked_names(fixture, association, fixtures),
                    target_values: linked_values(fixture, association, entities, fixtures),
                });

        Some(Self {
            id: fixture.id,
            name: fixture.name.clone(),
            entity_id: entity.id,
            entity_name: entity.name.clone(),
            elements: property_elements.chain(association_elements).collect(),
        })
    }

    pub(super) fn value_of(&self, element: &FixtureElement) -> Option<&str> {
        if self.entity_id != element.entity_id {
            return None;
        }

        let member = self
            .elements
            .iter()
            .find(|candidate| candidate.member_id == element.member_id)?;
        let Some(target_property_id) = element.target_property_id else {
            return Some(member.value.as_str());
        };

        member
            .target_values
            .iter()
            .find(|(property_id, _)| *property_id == target_property_id)
            .map(|(_, value)| value.as_str())
    }

    pub(super) fn sentence(&self) -> String {
        format!(
            "there are the following {}",
            pluralizer::pluralize(&self.entity_name.to_lowercase(), 2, false)
        )
    }
}

fn written(value: &PropertyValue) -> String {
    value
        .string_value
        .clone()
        .or_else(|| value.integer_value.map(|number| number.to_string()))
        .or_else(|| value.decimal_value.clone())
        .or_else(|| value.boolean_value.map(|boolean| boolean.to_string()))
        .unwrap_or_default()
}

fn linked_values(
    fixture: &DomainFixture,
    association: &DomainAssociation,
    entities: &[DomainEntity],
    fixtures: &[DomainFixture],
) -> Vec<(Uuid, String)> {
    let mut targets: Vec<&DomainFixture> = fixture
        .association_values
        .iter()
        .filter(|value| value.association_id == association.id)
        .filter_map(|value| {
            fixtures
                .iter()
                .find(|target| target.id == value.target_fixture_id)
        })
        .collect();
    targets.sort_unstable_by(|left, right| left.name.cmp(&right.name));

    entities
        .iter()
        .filter(|entity| entity.id == association.target_entity_id)
        .flat_map(|entity| entity.properties.iter())
        .map(|property| {
            let values: Vec<String> = targets
                .iter()
                .filter_map(|target| {
                    target
                        .property_values
                        .iter()
                        .find(|value| value.property_id == property.id)
                })
                .map(written)
                .collect();

            (property.id, values.join(", "))
        })
        .collect()
}

fn linked_names(
    fixture: &DomainFixture,
    association: &DomainAssociation,
    fixtures: &[DomainFixture],
) -> String {
    let mut names: Vec<&str> = fixture
        .association_values
        .iter()
        .filter(|value| value.association_id == association.id)
        .filter_map(|value| {
            fixtures
                .iter()
                .find(|target| target.id == value.target_fixture_id)
        })
        .map(|target| target.name.as_str())
        .collect();
    names.sort_unstable();

    names.join(", ")
}
