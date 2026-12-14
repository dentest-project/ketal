use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FixtureCell {
    pub row: usize,
    pub column: usize,
    #[serde(alias = "fixture_id")]
    pub fixture_id: Uuid,
}
