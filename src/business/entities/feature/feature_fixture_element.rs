use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeatureFixtureElement {
    pub(in crate::business::entities::feature) member_id: Uuid,
    pub(in crate::business::entities::feature) name: String,
    pub(in crate::business::entities::feature) value: String,
    pub(in crate::business::entities::feature) target_values: Vec<(Uuid, String)>,
}
