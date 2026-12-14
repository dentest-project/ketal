use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FixtureElement {
    #[serde(alias = "entity_id")]
    pub entity_id: Uuid,
    #[serde(alias = "member_id")]
    pub member_id: Uuid,
    #[serde(default, alias = "target_property_id")]
    pub target_property_id: Option<Uuid>,
}
