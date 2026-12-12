use super::{AssociationValue, DomainFixture, PropertyValue};
use crate::business::{
    EntityBuilder, OwnedEntityBuilder,
    entities::{domain_entity::DomainEntity, project::Project},
};
use uuid::Uuid;

pub struct DomainFixtureBuilder {
    entity: DomainFixture,
}

impl DomainFixtureBuilder {
    pub fn instantiating(mut self, entity: &DomainEntity) -> Self {
        self.entity.entity_id = entity.id;
        self
    }

    pub fn with_name(mut self, name: String) -> Self {
        self.entity.name = name;
        self
    }

    pub fn with_property_values(mut self, property_values: Vec<PropertyValue>) -> Self {
        self.entity.property_values = property_values
            .into_iter()
            .map(|value| value.kept_or_renewed(&[]))
            .collect();
        self
    }

    pub fn with_association_values(mut self, association_values: Vec<AssociationValue>) -> Self {
        self.entity.association_values = association_values
            .into_iter()
            .map(|value| value.kept_or_renewed(&[]))
            .collect();
        self
    }
}

impl OwnedEntityBuilder<DomainFixture, Project> for DomainFixtureBuilder {
    fn within(project: &Project) -> Self {
        Self {
            entity: DomainFixture {
                id: Uuid::new_v4(),
                project: project.clone(),
                entity_id: Uuid::nil(),
                name: String::new(),
                property_values: Vec::new(),
                association_values: Vec::new(),
            },
        }
    }

    fn build(self) -> DomainFixture {
        self.entity
    }
}

pub struct PropertyValueBuilder {
    entity: PropertyValue,
}

impl PropertyValueBuilder {
    pub fn identified_by(mut self, id: Option<Uuid>) -> Self {
        if let Some(id) = id {
            self.entity.id = id;
        }
        self
    }

    pub fn for_property(mut self, property_id: Uuid) -> Self {
        self.entity.property_id = property_id;
        self
    }

    pub fn with_string_value(mut self, value: Option<String>) -> Self {
        self.entity.string_value = value;
        self
    }

    pub fn with_integer_value(mut self, value: Option<i32>) -> Self {
        self.entity.integer_value = value;
        self
    }

    pub fn with_decimal_value(mut self, value: Option<String>) -> Self {
        self.entity.decimal_value = value;
        self
    }

    pub fn with_boolean_value(mut self, value: Option<bool>) -> Self {
        self.entity.boolean_value = value;
        self
    }
}

impl EntityBuilder<PropertyValue> for PropertyValueBuilder {
    fn init() -> Self {
        Self {
            entity: PropertyValue {
                id: Uuid::new_v4(),
                property_id: Uuid::nil(),
                property_name: None,
                string_value: None,
                integer_value: None,
                decimal_value: None,
                boolean_value: None,
            },
        }
    }

    fn build(self) -> PropertyValue {
        self.entity
    }
}

pub struct AssociationValueBuilder {
    entity: AssociationValue,
}

impl AssociationValueBuilder {
    pub fn identified_by(mut self, id: Option<Uuid>) -> Self {
        if let Some(id) = id {
            self.entity.id = id;
        }
        self
    }

    pub fn through(mut self, association_id: Uuid) -> Self {
        self.entity.association_id = association_id;
        self
    }

    pub fn targeting(mut self, target_fixture_id: Uuid) -> Self {
        self.entity.target_fixture_id = target_fixture_id;
        self
    }
}

impl EntityBuilder<AssociationValue> for AssociationValueBuilder {
    fn init() -> Self {
        Self {
            entity: AssociationValue {
                id: Uuid::new_v4(),
                association_id: Uuid::nil(),
                association_name: None,
                target_fixture_id: Uuid::nil(),
            },
        }
    }

    fn build(self) -> AssociationValue {
        self.entity
    }
}
