use super::AccessTokenOutput;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AccessTokenListOutput(pub Vec<AccessTokenOutput>);
