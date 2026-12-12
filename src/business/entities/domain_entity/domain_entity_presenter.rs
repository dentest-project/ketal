use super::{DomainAssociation, DomainEntity, DomainProperty, PropertyConstraint};
use crate::business::usecases::outputs::domain_entity::{
    DomainAssociationOutput, DomainEntityListOutput, DomainEntityOutput, DomainEntitySummaryOutput,
    DomainPropertyOutput, PropertyConstraintOutput,
};
use uuid::Uuid;

impl DomainEntitySummaryOutput {
    pub(crate) fn among(id: Uuid, entities: &[&DomainEntity]) -> Self {
        Self {
            id: id.to_string(),
            name: entities
                .iter()
                .find(|entity| entity.id == id)
                .map(|entity| entity.name.clone())
                .unwrap_or_default(),
        }
    }
}

impl From<&PropertyConstraint> for PropertyConstraintOutput {
    fn from(constraint: &PropertyConstraint) -> Self {
        Self {
            id: constraint.id.to_string(),
            kind: constraint.kind,
            string_value: constraint.string_value.clone(),
            integer_value: constraint.integer_value,
            decimal_value: constraint.decimal_value.clone(),
            format: constraint.format,
        }
    }
}

impl From<&DomainProperty> for DomainPropertyOutput {
    fn from(property: &DomainProperty) -> Self {
        let mut constraints: Vec<&PropertyConstraint> = property.constraints.iter().collect();
        constraints.sort_by(|left, right| left.compare_by_kind(right));

        Self {
            id: property.id.to_string(),
            name: property.name.clone(),
            description: property.description.clone(),
            position: property.position,
            kind: property.kind,
            nullable: property.nullable,
            constraints: constraints
                .into_iter()
                .map(PropertyConstraintOutput::from)
                .collect(),
        }
    }
}

impl DomainAssociationOutput {
    fn of(
        source: &DomainEntity,
        association: &DomainAssociation,
        entities: &[&DomainEntity],
    ) -> Self {
        Self {
            id: association.id.to_string(),
            source_entity: DomainEntitySummaryOutput::among(source.id, entities),
            source_name: association.source_name.clone(),
            source_cardinality: association.source_cardinality,
            source_position: association.source_position,
            target_entity: DomainEntitySummaryOutput::among(association.target_entity_id, entities),
            target_name: association.target_name.clone(),
            target_cardinality: association.target_cardinality,
            target_position: association.target_position,
            description: association.description.clone(),
        }
    }
}

impl DomainEntityOutput {
    pub(crate) fn of(entity: &DomainEntity, project_entities: &[DomainEntity]) -> Self {
        let entities: Vec<&DomainEntity> = std::iter::once(entity)
            .chain(
                project_entities
                    .iter()
                    .filter(|other| other.id != entity.id),
            )
            .collect();
        let mut properties: Vec<&DomainProperty> = entity.properties.iter().collect();
        properties.sort_by(|left, right| left.compare_by_position(right));
        let mut associations: Vec<&DomainAssociation> = entity.associations.iter().collect();
        associations.sort_by(|left, right| left.compare_by_source_position(right));
        let mut target_associations: Vec<(&DomainEntity, &DomainAssociation)> = entities
            .iter()
            .flat_map(|source| {
                source
                    .associations
                    .iter()
                    .filter(|association| association.target_entity_id == entity.id)
                    .map(move |association| (*source, association))
            })
            .collect();
        target_associations.sort_by(|(_, left), (_, right)| left.compare_by_target_position(right));

        Self {
            id: entity.id.to_string(),
            name: entity.name.clone(),
            description: entity.description.clone(),
            properties: properties
                .into_iter()
                .map(DomainPropertyOutput::from)
                .collect(),
            associations: associations
                .into_iter()
                .map(|association| DomainAssociationOutput::of(entity, association, &entities))
                .collect(),
            target_associations: target_associations
                .into_iter()
                .map(|(source, association)| {
                    DomainAssociationOutput::of(source, association, &entities)
                })
                .collect(),
        }
    }
}

impl From<&[DomainEntity]> for DomainEntityListOutput {
    fn from(entities: &[DomainEntity]) -> Self {
        Self(
            entities
                .iter()
                .map(|entity| DomainEntityOutput::of(entity, entities))
                .collect(),
        )
    }
}
