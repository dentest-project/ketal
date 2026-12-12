use super::{
    Cardinality, ConstraintKind, DomainAssociation, DomainEntity, DomainProperty,
    PropertyConstraint, PropertyType, StringFormat, temporal::canonical_decimal,
};
use crate::business::{EntityBuilder, OwnedEntityBuilder, entities::project::Project};
use uuid::Uuid;

pub struct DomainEntityBuilder {
    entity: DomainEntity,
}

impl DomainEntityBuilder {
    pub fn with_name(mut self, name: String) -> Self {
        self.entity.name = name;
        self
    }

    pub fn with_description(mut self, description: String) -> Self {
        self.entity.description = description;
        self
    }

    pub fn with_properties(mut self, properties: Vec<DomainProperty>) -> Self {
        self.entity.properties = properties
            .into_iter()
            .map(|property| property.kept_or_renewed(&[]))
            .collect();
        self
    }

    pub fn with_associations(mut self, associations: Vec<DomainAssociation>) -> Self {
        self.entity.associations = associations
            .into_iter()
            .map(|association| association.kept_or_renewed(&[]))
            .collect();
        self
    }
}

impl OwnedEntityBuilder<DomainEntity, Project> for DomainEntityBuilder {
    fn within(project: &Project) -> Self {
        Self {
            entity: DomainEntity {
                id: Uuid::new_v4(),
                project: project.clone(),
                name: String::new(),
                description: String::new(),
                properties: Vec::new(),
                associations: Vec::new(),
            },
        }
    }

    fn build(self) -> DomainEntity {
        self.entity
    }
}

pub struct DomainPropertyBuilder {
    entity: DomainProperty,
}

impl DomainPropertyBuilder {
    pub fn identified_by(mut self, id: Option<Uuid>) -> Self {
        if let Some(id) = id {
            self.entity.id = id;
        }
        self
    }

    pub fn with_name(mut self, name: String) -> Self {
        self.entity.name = name;
        self
    }

    pub fn with_description(mut self, description: String) -> Self {
        self.entity.description = description;
        self
    }

    pub fn at_position(mut self, position: i32) -> Self {
        self.entity.position = position;
        self
    }

    pub fn of_type(mut self, kind: PropertyType) -> Self {
        self.entity.kind = kind;
        self
    }

    pub fn nullable(mut self, nullable: bool) -> Self {
        self.entity.nullable = nullable;
        self
    }

    pub fn with_constraints(mut self, constraints: Vec<PropertyConstraint>) -> Self {
        self.entity.constraints = constraints;
        self
    }
}

impl EntityBuilder<DomainProperty> for DomainPropertyBuilder {
    fn init() -> Self {
        Self {
            entity: DomainProperty {
                id: Uuid::new_v4(),
                name: String::new(),
                description: String::new(),
                position: 0,
                kind: PropertyType::String,
                nullable: false,
                constraints: Vec::new(),
            },
        }
    }

    fn build(self) -> DomainProperty {
        self.entity
    }
}

pub struct PropertyConstraintBuilder {
    entity: PropertyConstraint,
}

impl PropertyConstraintBuilder {
    pub fn identified_by(mut self, id: Option<Uuid>) -> Self {
        if let Some(id) = id {
            self.entity.id = id;
        }
        self
    }

    pub fn of_kind(mut self, kind: ConstraintKind) -> Self {
        self.entity.kind = kind;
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
        self.entity.decimal_value = value.map(canonical_decimal);
        self
    }

    pub fn with_format(mut self, format: Option<StringFormat>) -> Self {
        self.entity.format = format;
        self
    }
}

impl EntityBuilder<PropertyConstraint> for PropertyConstraintBuilder {
    fn init() -> Self {
        Self {
            entity: PropertyConstraint {
                id: Uuid::new_v4(),
                kind: ConstraintKind::Format,
                string_value: None,
                integer_value: None,
                decimal_value: None,
                format: None,
            },
        }
    }

    fn build(self) -> PropertyConstraint {
        self.entity
    }
}

pub struct DomainAssociationBuilder {
    entity: DomainAssociation,
}

impl DomainAssociationBuilder {
    pub fn identified_by(mut self, id: Option<Uuid>) -> Self {
        if let Some(id) = id {
            self.entity.id = id;
        }
        self
    }

    pub fn named(mut self, source_name: String, target_name: String) -> Self {
        self.entity.source_name = source_name;
        self.entity.target_name = target_name;
        self
    }

    pub fn with_cardinalities(mut self, source: Cardinality, target: Cardinality) -> Self {
        self.entity.source_cardinality = source;
        self.entity.target_cardinality = target;
        self
    }

    pub fn at_positions(mut self, source: i32, target: i32) -> Self {
        self.entity.source_position = source;
        self.entity.target_position = target;
        self
    }

    pub fn targeting(mut self, target_entity_id: Uuid) -> Self {
        self.entity.target_entity_id = target_entity_id;
        self
    }

    pub fn with_description(mut self, description: Option<String>) -> Self {
        self.entity.description = description;
        self
    }
}

impl EntityBuilder<DomainAssociation> for DomainAssociationBuilder {
    fn init() -> Self {
        Self {
            entity: DomainAssociation {
                id: Uuid::new_v4(),
                source_name: String::new(),
                source_cardinality: Cardinality::Many,
                source_position: 0,
                target_entity_id: Uuid::nil(),
                target_name: String::new(),
                target_cardinality: Cardinality::Many,
                target_position: 0,
                description: None,
            },
        }
    }

    fn build(self) -> DomainAssociation {
        self.entity
    }
}
