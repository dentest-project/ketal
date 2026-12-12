#![cfg(test)]

use crate::business::{
    entities::{
        domain_fixture::{
            AssociationValue, DomainFixture, PropertyValue,
            domain_fixture_gateway::{DomainFixtureGateway, GatewayFuture},
        },
        project::{Project, project_gateway::in_memory_project_gateway::project_from_record},
    },
    error::{DomainFixtureAlreadyExistsError, UnexpectedError},
    in_memory_database::InMemoryDatabase,
};
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone)]
pub(crate) struct DomainFixtureRecord {
    pub(crate) project_id: Uuid,
    pub(crate) entity_id: Uuid,
    name: String,
    property_values: Vec<PropertyValue>,
    pub(crate) association_values: Vec<AssociationValue>,
}

pub struct InMemoryDomainFixtureGateway {
    database: Arc<InMemoryDatabase>,
}

impl InMemoryDomainFixtureGateway {
    pub(crate) fn new(database: Arc<InMemoryDatabase>) -> Self {
        Self { database }
    }

    fn fixture_from_record(
        &self,
        id: Uuid,
        record: DomainFixtureRecord,
    ) -> Result<DomainFixture, UnexpectedError> {
        let entities = self
            .database
            .domain_entities
            .rows()
            .map_err(|_| UnexpectedError)?;
        let fixtures = self
            .database
            .domain_fixtures
            .rows()
            .map_err(|_| UnexpectedError)?;
        let schema = entities.get(&record.entity_id);
        let association_of = |association_id: Uuid| {
            entities
                .values()
                .flat_map(|entity| entity.associations.iter())
                .find(|association| association.id == association_id)
        };
        let mut property_values = record.property_values;
        for value in &mut property_values {
            value.property_name = schema.and_then(|schema| schema.property_name(value.property_id));
        }
        property_values
            .sort_by_key(|value| schema.and_then(|schema| schema.property_rank(value.property_id)));
        let mut association_values = record.association_values;
        for value in &mut association_values {
            value.association_name = association_of(value.association_id)
                .map(|association| association.source_name.clone());
        }
        association_values.sort_by_key(|value| {
            (
                association_of(value.association_id).map(|association| {
                    (association.source_position, association.source_name.clone())
                }),
                fixtures
                    .get(&value.target_fixture_id)
                    .map(|target| target.name.clone()),
            )
        });

        Ok(DomainFixture {
            id,
            project: project_from_record(&self.database, record.project_id)
                .map_err(|_| UnexpectedError)?,
            entity_id: record.entity_id,
            name: record.name,
            property_values,
            association_values,
        })
    }
}

impl DomainFixtureGateway for InMemoryDomainFixtureGateway {
    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<DomainFixture>> {
        Box::pin(async move {
            Ok(self
                .database
                .domain_fixtures
                .rows()?
                .remove(&id)
                .map(|record| self.fixture_from_record(id, record))
                .transpose()?)
        })
    }

    fn find_by_project<'a>(
        &'a self,
        project: &'a Project,
    ) -> GatewayFuture<'a, Vec<DomainFixture>> {
        Box::pin(async move {
            Ok(self
                .database
                .domain_fixtures
                .rows()?
                .into_iter()
                .filter(|(_, record)| record.project_id == project.id)
                .map(|(id, record)| self.fixture_from_record(id, record))
                .collect::<Result<Vec<_>, _>>()?)
        })
    }

    fn save<'a>(&'a self, fixture: &'a DomainFixture) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let mut fixtures = self.database.domain_fixtures.lock()?;
            let name_taken = fixtures.iter().any(|(id, record)| {
                *id != fixture.id
                    && record.entity_id == fixture.entity_id
                    && record.name == fixture.name
            });
            if name_taken {
                return Err(DomainFixtureAlreadyExistsError.into());
            }
            fixtures.insert(
                fixture.id,
                DomainFixtureRecord {
                    project_id: fixture.project.id,
                    entity_id: fixture.entity_id,
                    name: fixture.name.clone(),
                    property_values: fixture.property_values.clone(),
                    association_values: fixture.association_values.clone(),
                },
            );

            Ok(())
        })
    }

    fn delete<'a>(&'a self, fixture: &'a DomainFixture) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            self.database.domain_fixtures.lock()?.remove(&fixture.id);

            Ok(())
        })
    }
}
