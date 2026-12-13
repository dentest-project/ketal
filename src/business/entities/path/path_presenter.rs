use super::Path;
use crate::business::{
    entities::{feature::Feature, project::Project},
    usecases::outputs::{
        feature::FeatureSummaryOutput,
        path::{
            FolderDetailedOutput, FolderParentOutput, FolderTreeOutput, PathListItemOutput,
            PulledFolderOutput,
        },
        project::ProjectSummaryOutput,
    },
};

impl From<&Path> for PathListItemOutput {
    fn from(path: &Path) -> Self {
        Self {
            id: path.id.to_string(),
            name: path.path.clone(),
            slug: path.slug.clone(),
        }
    }
}

impl From<&Path> for FolderParentOutput {
    fn from(path: &Path) -> Self {
        Self {
            id: path.id.to_string(),
            name: path.path.clone(),
            slug: path.slug.clone(),
            parent: path
                .parent
                .as_deref()
                .map(|parent| Box::new(FolderParentOutput::from(parent))),
        }
    }
}

pub struct FolderContents<'a> {
    pub folder: &'a Path,
    pub project: &'a Project,
    pub sub_folders: &'a [Path],
    pub features: &'a [Feature],
}

impl From<FolderContents<'_>> for FolderDetailedOutput {
    fn from(contents: FolderContents<'_>) -> Self {
        Self {
            id: contents.folder.id.to_string(),
            name: contents.folder.path.clone(),
            slug: contents.folder.slug.clone(),
            parent: contents
                .folder
                .parent
                .as_deref()
                .map(FolderParentOutput::from),
            project: contents.project.into(),
            sub_folders: contents
                .sub_folders
                .iter()
                .map(PathListItemOutput::from)
                .collect(),
            features: contents
                .features
                .iter()
                .map(FeatureSummaryOutput::from)
                .collect(),
        }
    }
}

pub struct FolderTree<'a> {
    pub folders: &'a [Path],
    pub project: &'a Project,
}

impl From<FolderTree<'_>> for crate::business::usecases::outputs::path::ProjectFolderTreeOutput {
    fn from(tree: FolderTree<'_>) -> Self {
        let root = tree.folders.iter().find(|folder| folder.parent.is_none());

        Self {
            project: ProjectSummaryOutput::from(tree.project),
            root_folder: root.map(|root| folder_tree(root, tree.folders)),
        }
    }
}

fn folder_tree(folder: &Path, folders: &[Path]) -> FolderTreeOutput {
    let mut sub_folders: Vec<&Path> = folders
        .iter()
        .filter(|candidate| {
            candidate
                .parent
                .as_deref()
                .is_some_and(|parent| parent.id == folder.id)
        })
        .collect();
    sub_folders.sort_by_key(|sub_folder| sub_folder.path.to_lowercase());

    FolderTreeOutput {
        id: folder.id.to_string(),
        name: folder.path.clone(),
        slug: folder.slug.clone(),
        sub_folders: sub_folders
            .into_iter()
            .map(|sub_folder| folder_tree(sub_folder, folders))
            .collect(),
    }
}

impl From<&Path> for PulledFolderOutput {
    fn from(folder: &Path) -> Self {
        Self {
            path: folder.slug_path(),
        }
    }
}
