use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DomainEntitySummaryOutput {
    pub id: String,
    pub name: String,
}
