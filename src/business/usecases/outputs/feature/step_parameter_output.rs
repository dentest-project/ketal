use crate::business::entities::feature::FixtureCell;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct StepPartReferenceOutput {
    pub id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StepParameterOutput {
    Inline {
        id: String,
        content: String,
        step_part: StepPartReferenceOutput,
        fixture_id: Option<String>,
    },
    Multiline {
        id: String,
        content: String,
    },
    Table {
        id: String,
        content: Vec<Vec<String>>,
        header_row: bool,
        header_column: bool,
        fixture_cells: Vec<FixtureCell>,
    },
}
