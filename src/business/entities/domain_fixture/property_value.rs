use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PropertyValue {
    pub(in crate::business::entities) id: Uuid,
    pub(in crate::business::entities) property_id: Uuid,
    pub(in crate::business::entities) property_name: Option<String>,
    pub(in crate::business::entities) string_value: Option<String>,
    pub(in crate::business::entities) integer_value: Option<i32>,
    pub(in crate::business::entities) decimal_value: Option<String>,
    pub(in crate::business::entities) boolean_value: Option<bool>,
}

impl PropertyValue {
    pub(in crate::business::entities) fn kept_or_renewed(
        mut self,
        existing: &[PropertyValue],
    ) -> Self {
        if !existing.iter().any(|value| value.id == self.id) {
            self.id = Uuid::new_v4();
        }
        self
    }
}
