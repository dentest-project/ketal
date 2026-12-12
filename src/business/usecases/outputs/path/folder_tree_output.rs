use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FolderTreeOutput {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub sub_folders: Vec<FolderTreeOutput>,
}
