use super::DomainEntity;
use uuid::Uuid;

impl DomainEntity {
    pub(crate) fn id(&self) -> Uuid {
        self.id
    }

    pub(crate) fn members(&self) -> Vec<(String, Uuid)> {
        self.properties
            .iter()
            .map(|property| (property.name.clone(), property.id))
            .chain(
                self.associations
                    .iter()
                    .map(|association| (association.source_name.clone(), association.id)),
            )
            .collect()
    }
}
