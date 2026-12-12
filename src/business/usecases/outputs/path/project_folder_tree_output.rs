use super::FolderTreeOutput;
use crate::business::usecases::outputs::project::ProjectSummaryOutput;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ProjectFolderTreeOutput {
    pub project: ProjectSummaryOutput,
    pub root_folder: Option<FolderTreeOutput>,
}
