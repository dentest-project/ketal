use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssociationValue {
    pub(in crate::business::entities) id: Uuid,
    pub(in crate::business::entities) association_id: Uuid,
    pub(in crate::business::entities) association_name: Option<String>,
    pub(in crate::business::entities) target_fixture_id: Uuid,
}

impl AssociationValue {
    pub(in crate::business::entities) fn kept_or_renewed(
        mut self,
        existing: &[AssociationValue],
    ) -> Self {
        if !existing.iter().any(|value| value.id == self.id) {
            self.id = Uuid::new_v4();
        }
        self
    }
}
