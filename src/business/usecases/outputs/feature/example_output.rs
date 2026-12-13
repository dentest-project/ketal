use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ExampleOutput {
    pub name: String,
    pub values: Vec<String>,
}
