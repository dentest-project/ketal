use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TagOutput {
    pub id: String,
    pub name: String,
    pub color: String,
}
