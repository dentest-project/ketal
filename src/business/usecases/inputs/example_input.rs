use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct ExampleInput {
    #[transform(trim)]
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    pub values: Vec<String>,
}

impl ExampleInput {
    pub(crate) fn into_example(self) -> (String, Vec<String>) {
        (self.name, self.values)
    }
}
