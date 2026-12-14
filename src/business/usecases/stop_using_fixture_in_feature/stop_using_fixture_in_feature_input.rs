use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct StopUsingFixtureInFeatureInput {
    pub feature_id: Uuid,
    pub fixture_id: Uuid,
}
