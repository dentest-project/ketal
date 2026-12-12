use super::UserListItemOutput;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct UserListOutput(pub Vec<UserListItemOutput>);
