use crate::business::entities::feature::FixtureCell;
use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct FillTableParameterInput {
    pub feature_id: Uuid,
    pub scenario_step_id: Uuid,
    pub content: Vec<Vec<String>>,
    pub header_row: bool,
    pub header_column: bool,
    #[serde(default)]
    pub fixture_cells: Vec<FixtureCell>,
}
