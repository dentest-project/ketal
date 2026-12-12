use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PropertySummaryOutput {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PropertyValueOutput {
    pub id: String,
    pub property: PropertySummaryOutput,
    pub string_value: Option<String>,
    pub integer_value: Option<i32>,
    pub decimal_value: Option<String>,
    pub boolean_value: Option<bool>,
}
