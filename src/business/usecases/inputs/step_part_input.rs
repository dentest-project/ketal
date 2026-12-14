use crate::business::{
    EntityBuilder,
    entities::step::{
        FakeDataType, FixtureElement, StepPart, StepPartBuilder, StepPartStrategy, StepPartType,
    },
};
use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct StepPartInput {
    #[serde(default)]
    pub id: Option<Uuid>,
    #[serde(rename = "type")]
    pub kind: StepPartType,
    #[transform(trim)]
    #[validate(length(min = 1, max = 255))]
    pub content: String,
    #[serde(default)]
    pub strategy: Option<StepPartStrategy>,
    #[serde(default)]
    pub choices: Option<Vec<String>>,
    #[serde(default)]
    pub fake_data_type: Option<FakeDataType>,
    #[serde(default)]
    pub fixture_element: Option<FixtureElement>,
}

impl StepPartInput {
    pub(crate) fn into_part(self) -> StepPart {
        StepPartBuilder::init()
            .identified_by(self.id)
            .of_type(self.kind)
            .with_content(self.content)
            .with_strategy(self.strategy)
            .with_choices(self.choices)
            .with_fake_data_type(self.fake_data_type)
            .with_fixture_element(self.fixture_element)
            .build()
    }
}
