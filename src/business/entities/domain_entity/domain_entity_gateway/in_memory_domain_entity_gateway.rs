#![cfg(test)]

use crate::business::{
    entities::{
        domain_entity::{
            DomainAssociation, DomainEntity, DomainProperty,
            domain_entity_gateway::{DomainEntityGateway, GatewayFuture},
        },
        project::{Project, project_gateway::in_memory_project_gateway::project_from_record},
    },
    error::{DomainEntityAlreadyExistsError, UnexpectedError},
    in_memory_database::InMemoryDatabase,
};
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone)]
pub(crate) struct DomainEntityRecord {
    pub(crate) project_id: Uuid,
    pub(crate) name: String,
    description: String,
    pub(crate) properties: Vec<DomainProperty>,
    pub(crate) associations: Vec<DomainAssociation>,
}

impl DomainEntityRecord {
    pub(crate) fn property_name(&self, id: Uuid) -> Option<String> {
        self.properties
            .iter()
            .find(|property| property.id == id)
            .map(|property| property.name.clone())
    }

    pub(crate) fn property_rank(&self, id: Uuid) -> Option<(i32, String)> {
        self.properties
            .iter()
            .find(|property| property.id == id)
            .map(|property| (property.position, property.name.clone()))
    }
}

pub struct InMemoryDomainEntityGateway {
    database: Arc<InMemoryDatabase>,
}

impl InMemoryDomainEntityGateway {
    pub(crate) fn new(database: Arc<InMemoryDatabase>) -> Self {
        Self { database }
    }

    fn entity_from_record(
        &self,
        id: Uuid,
        record: DomainEntityRecord,
    ) -> Result<DomainEntity, UnexpectedError> {
        let mut properties = record.properties;
        for property in &mut properties {
            property
                .constraints
                .sort_by(|left, right| left.compare_by_kind(right));
        }
        properties.sort_by(DomainProperty::compare_by_position);
        let mut associations = record.associations;
        associations.sort_by(DomainAssociation::compare_by_source_position);

        Ok(DomainEntity {
            id,
            project: project_from_record(&self.database, record.project_id)
                .map_err(|_| UnexpectedError)?,
            name: record.name,
            description: record.description,
            properties,
            associations,
        })
    }
}

impl DomainEntityGateway for InMemoryDomainEntityGateway {
    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<DomainEntity>> {
        Box::pin(async move {
            Ok(self
                .database
                .domain_entities
                .rows()?
                .remove(&id)
                .map(|record| self.entity_from_record(id, record))
                .transpose()?)
        })
    }

    fn find_by_project<'a>(&'a self, project: &'a Project) -> GatewayFuture<'a, Vec<DomainEntity>> {
        Box::pin(async move {
            let mut entities = self
                .database
                .domain_entities
                .rows()?
                .into_iter()
                .filter(|(_, record)| record.project_id == project.id)
                .map(|(id, record)| self.entity_from_record(id, record))
                .collect::<Result<Vec<_>, _>>()?;
            entities.sort_by(DomainEntity::compare_for_listing);

            Ok(entities)
        })
    }

    fn save<'a>(&'a self, entity: &'a DomainEntity) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let mut entities = self.database.domain_entities.lock()?;
            let name_taken = entities.iter().any(|(id, record)| {
                *id != entity.id
                    && record.project_id == entity.project.id
                    && record.name == entity.name
            });
            if name_taken {
                return Err(DomainEntityAlreadyExistsError.into());
            }
            entities.insert(
                entity.id,
                DomainEntityRecord {
                    project_id: entity.project.id,
                    name: entity.name.clone(),
                    description: entity.description.clone(),
                    properties: entity.properties.clone(),
                    associations: entity.associations.clone(),
                },
            );

            Ok(())
        })
    }

    fn delete<'a>(&'a self, entity: &'a DomainEntity) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let mut entities = self.database.domain_entities.lock()?;
            let doomed_associations: Vec<Uuid> = entities
                .iter()
                .flat_map(|(id, record)| {
                    record
                        .associations
                        .iter()
                        .filter(move |association| {
                            *id == entity.id || association.target_entity_id == entity.id
                        })
                        .map(|association| association.id)
                })
                .collect();
            let mut fixtures = self.database.domain_fixtures.lock()?;
            let doomed_fixtures: Vec<Uuid> = fixtures
                .iter()
                .filter(|(_, record)| record.entity_id == entity.id)
                .map(|(id, _)| *id)
                .collect();
            fixtures.retain(|id, _| !doomed_fixtures.contains(id));
            for record in fixtures.values_mut() {
                record.association_values.retain(|value| {
                    !doomed_fixtures.contains(&value.target_fixture_id)
                        && !doomed_associations.contains(&value.association_id)
                });
            }
            entities.remove(&entity.id);
            for record in entities.values_mut() {
                record
                    .associations
                    .retain(|association| association.target_entity_id != entity.id);
            }

            Ok(())
        })
    }
}
