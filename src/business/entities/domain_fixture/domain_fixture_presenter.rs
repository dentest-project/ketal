use super::{AssociationValue, DomainFixture, PropertyValue};
use crate::business::{
    entities::domain_entity::DomainEntity,
    usecases::outputs::{
        domain_entity::DomainEntitySummaryOutput,
        domain_fixture::{
            AssociationSummaryOutput, AssociationValueOutput, DomainFixtureListOutput,
            DomainFixtureOutput, FixtureSummaryOutput, PropertySummaryOutput, PropertyValueOutput,
        },
    },
};

struct Context<'a> {
    entities: Vec<&'a DomainEntity>,
    fixtures: Vec<&'a DomainFixture>,
}

impl Context<'_> {
    fn entity_summary(&self, fixture: &DomainFixture) -> DomainEntitySummaryOutput {
        DomainEntitySummaryOutput::among(fixture.entity_id, &self.entities)
    }

    fn property_value(
        &self,
        fixture: &DomainFixture,
        value: &PropertyValue,
    ) -> PropertyValueOutput {
        let name = self
            .entities
            .iter()
            .find(|entity| fixture.instantiates(entity))
            .and_then(|entity| entity.property(value.property_id))
            .map(|property| property.name.clone())
            .or_else(|| value.property_name.clone())
            .unwrap_or_default();

        PropertyValueOutput {
            id: value.id.to_string(),
            property: PropertySummaryOutput {
                id: value.property_id.to_string(),
                name,
            },
            string_value: value.string_value.clone(),
            integer_value: value.integer_value,
            decimal_value: value.decimal_value.clone(),
            boolean_value: value.boolean_value,
        }
    }

    fn association_value(&self, value: &AssociationValue) -> AssociationValueOutput {
        let association = self
            .entities
            .iter()
            .find_map(|entity| entity.association(value.association_id));
        let target = self
            .fixtures
            .iter()
            .find(|fixture| fixture.id == value.target_fixture_id);

        AssociationValueOutput {
            id: value.id.to_string(),
            association: AssociationSummaryOutput {
                id: value.association_id.to_string(),
                source_name: association
                    .map(|association| association.source_name.clone())
                    .unwrap_or_default(),
                target_name: association
                    .map(|association| association.target_name.clone())
                    .unwrap_or_default(),
                target_entity: DomainEntitySummaryOutput::among(
                    association.map_or(uuid::Uuid::nil(), |association| {
                        association.target_entity_id
                    }),
                    &self.entities,
                ),
            },
            target_fixture: FixtureSummaryOutput {
                id: value.target_fixture_id.to_string(),
                name: target.map(|target| target.name.clone()).unwrap_or_default(),
                entity: DomainEntitySummaryOutput::among(
                    target.map_or(uuid::Uuid::nil(), |target| target.entity_id),
                    &self.entities,
                ),
            },
        }
    }

    fn fixture(&self, fixture: &DomainFixture) -> DomainFixtureOutput {
        let schema = self
            .entities
            .iter()
            .find(|entity| fixture.instantiates(entity));
        let mut property_values: Vec<&PropertyValue> = fixture.property_values.iter().collect();
        property_values.sort_by_key(|value| {
            schema
                .and_then(|schema| schema.property(value.property_id))
                .map(|property| (property.position, property.name.clone()))
        });
        let mut association_values: Vec<AssociationValueOutput> = fixture
            .association_values
            .iter()
            .map(|value| self.association_value(value))
            .collect();
        association_values.sort_by_key(|value| {
            (
                schema
                    .and_then(|schema| {
                        schema
                            .associations
                            .iter()
                            .find(|association| association.id.to_string() == value.association.id)
                    })
                    .map(|association| association.source_position),
                value.association.source_name.clone(),
                value.target_fixture.name.clone(),
            )
        });

        DomainFixtureOutput {
            id: fixture.id.to_string(),
            name: fixture.name.clone(),
            entity: self.entity_summary(fixture),
            property_values: property_values
                .into_iter()
                .map(|value| self.property_value(fixture, value))
                .collect(),
            association_values,
        }
    }
}

impl DomainFixtureOutput {
    pub(crate) fn of(
        fixture: &DomainFixture,
        entities: &[DomainEntity],
        fixtures: &[DomainFixture],
    ) -> Self {
        Context {
            entities: entities.iter().collect(),
            fixtures: std::iter::once(fixture)
                .chain(fixtures.iter().filter(|other| other.id != fixture.id))
                .collect(),
        }
        .fixture(fixture)
    }
}

impl DomainFixtureListOutput {
    pub(crate) fn of(entities: &[DomainEntity], fixtures: &[DomainFixture]) -> Self {
        let context = Context {
            entities: entities.iter().collect(),
            fixtures: fixtures.iter().collect(),
        };
        let mut listed: Vec<&DomainFixture> = fixtures.iter().collect();
        listed.sort_by(|left, right| left.compare_for_listing(right, entities));

        Self(
            listed
                .into_iter()
                .map(|fixture| context.fixture(fixture))
                .collect(),
        )
    }
}
