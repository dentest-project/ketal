use super::Cardinality;
use std::cmp::Ordering;
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DomainAssociation {
    pub(in crate::business::entities) id: Uuid,
    pub(in crate::business::entities) source_name: String,
    pub(in crate::business::entities) source_cardinality: Cardinality,
    pub(in crate::business::entities) source_position: i32,
    pub(in crate::business::entities) target_entity_id: Uuid,
    pub(in crate::business::entities) target_name: String,
    pub(in crate::business::entities) target_cardinality: Cardinality,
    pub(in crate::business::entities) target_position: i32,
    pub(in crate::business::entities) description: Option<String>,
}

impl DomainAssociation {
    pub(in crate::business::entities) fn compare_by_source_position(
        &self,
        other: &Self,
    ) -> Ordering {
        (self.source_position, &self.source_name).cmp(&(other.source_position, &other.source_name))
    }

    pub(in crate::business::entities) fn compare_by_target_position(
        &self,
        other: &Self,
    ) -> Ordering {
        (self.target_position, &self.target_name).cmp(&(other.target_position, &other.target_name))
    }

    pub(in crate::business::entities) fn kept_or_renewed(
        mut self,
        existing: &[DomainAssociation],
    ) -> Self {
        if !existing.iter().any(|association| association.id == self.id) {
            self.id = Uuid::new_v4();
        }
        self
    }
}
