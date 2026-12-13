pub mod path_builder;
pub mod path_gateway;
pub mod path_presenter;

#[cfg(test)]
mod path_test_stub;

pub use path_builder::PathBuilder;

use crate::business::error::{
    FolderCannotBeMovedIntoItselfError, FolderCannotBeMovedToAnotherProjectError,
    RootFolderCannotBeChangedError,
};
use uuid::Uuid;

const ROOT_SLUG: &str = "root";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Path {
    pub(super) id: Uuid,
    pub(in crate::business::entities) path: String,
    pub(in crate::business::entities) slug: String,
    summary: String,
    pub(in crate::business::entities) parent: Option<Box<Path>>,
}

impl Path {
    pub(crate) fn ensure_is_not_root(&self) -> Result<(), RootFolderCannotBeChangedError> {
        if self.parent.is_some() {
            Ok(())
        } else {
            Err(RootFolderCannotBeChangedError)
        }
    }

    pub(crate) fn rename(&mut self, name: String) {
        self.slug = slug_from_name(&name);
        self.path = name;
    }

    pub(crate) fn ensure_belongs_to_same_project_as(
        &self,
        other: &Path,
    ) -> Result<(), FolderCannotBeMovedToAnotherProjectError> {
        if self.root().id == other.root().id {
            Ok(())
        } else {
            Err(FolderCannotBeMovedToAnotherProjectError)
        }
    }

    pub(crate) fn ensure_does_not_contain(
        &self,
        new_parent: &Path,
    ) -> Result<(), FolderCannotBeMovedIntoItselfError> {
        if new_parent.lineage().any(|folder| folder.id == self.id) {
            Err(FolderCannotBeMovedIntoItselfError)
        } else {
            Ok(())
        }
    }

    pub(crate) fn move_into(&mut self, new_parent: &Path) {
        self.parent = Some(Box::new(new_parent.clone()));
    }

    pub(in crate::business::entities) fn lineage(&self) -> impl Iterator<Item = &Path> {
        std::iter::successors(Some(self), |folder| folder.parent.as_deref())
    }

    pub(crate) fn pullable_among(folders: &[Path]) -> Vec<&Path> {
        let mut pullable: Vec<&Path> = folders
            .iter()
            .filter(|folder| folder.parent.is_some())
            .filter(|folder| !folders.iter().any(|other| other.is_inside(folder)))
            .collect();
        pullable.sort_by_key(|folder| folder.slug_path());

        pullable
    }

    fn is_inside(&self, folder: &Path) -> bool {
        self.parent
            .as_deref()
            .is_some_and(|parent| parent.id == folder.id)
    }

    fn slug_path(&self) -> String {
        let mut slugs: Vec<&str> = self
            .lineage()
            .filter(|folder| folder.parent.is_some())
            .map(|folder| folder.slug.as_str())
            .collect();
        slugs.reverse();

        format!("/{}", slugs.join("/"))
    }

    fn root(&self) -> &Path {
        self.lineage().last().unwrap_or(self)
    }
}

fn slug_from_name(name: &str) -> String {
    let slug: String = slug::slugify(name).chars().take(255).collect();

    if slug.is_empty() {
        ROOT_SLUG.to_owned()
    } else {
        slug
    }
}
