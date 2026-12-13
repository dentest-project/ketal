use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PulledFolderOutput {
    pub path: String,
}
