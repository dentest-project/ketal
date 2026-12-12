use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FolderParentOutput {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub parent: Option<Box<FolderParentOutput>>,
}
