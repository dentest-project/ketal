use super::AccessTokenOutput;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CreatedAccessTokenOutput {
    #[serde(flatten)]
    pub access_token: AccessTokenOutput,
    pub token: String,
}
