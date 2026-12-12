use super::{FolderParentOutput, PathListItemOutput};
use crate::business::usecases::outputs::{
    feature::FeatureSummaryOutput, project::ProjectSummaryOutput,
};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FolderDetailedOutput {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub parent: Option<FolderParentOutput>,
    pub project: ProjectSummaryOutput,
    pub sub_folders: Vec<PathListItemOutput>,
    pub features: Vec<FeatureSummaryOutput>,
}
