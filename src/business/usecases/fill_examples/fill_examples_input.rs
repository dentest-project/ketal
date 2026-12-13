use crate::business::usecases::inputs::ExampleInput;
use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct FillExamplesInput {
    pub feature_id: Uuid,
    pub scenario_id: Uuid,
    pub examples: Vec<ExampleInput>,
}
