#![cfg(test)]

use crate::business::entities::{project::Project, project_user::ProjectUser};
use crate::business::{
    entities::{
        feature::feature_gateway::in_memory_feature_gateway::delete_feature_records,
        path::{
            Path,
            path_gateway::{GatewayFuture, PathGateway, PathGatewayError},
        },
    },
    error::{FolderAlreadyExistsError, GatewayError, UnexpectedError},
    in_memory_database::InMemoryDatabase,
};
use std::{collections::BTreeMap, sync::Arc};
use uuid::Uuid;

#[derive(Clone)]
pub(crate) struct PathRecord {
    name: String,
    slug: String,
    summary: String,
    pub(crate) parent_id: Option<Uuid>,
}

pub(crate) type PathRecords = BTreeMap<Uuid, PathRecord>;

pub(crate) fn path_from_records(id: Uuid, records: &PathRecords) -> Result<Path, UnexpectedError> {
    let record = records.get(&id).ok_or(UnexpectedError)?;
    let parent = record
        .parent_id
        .map(|parent_id| path_from_records(parent_id, records).map(Box::new))
        .transpose()?;

    Ok(Path {
        id,
        path: record.name.clone(),
        slug: record.slug.clone(),
        summary: record.summary.clone(),
        parent,
    })
}

pub(crate) fn root_id_of(id: Uuid, records: &PathRecords) -> Option<Uuid> {
    let mut current = id;

    for _ in 0..=records.len() {
        match records.get(&current)?.parent_id {
            Some(parent_id) => current = parent_id,
            None => return Some(current),
        }
    }

    None
}

pub(crate) fn subtree_ids(id: Uuid, records: &PathRecords) -> Vec<Uuid> {
    let mut ids = vec![id];
    let mut index = 0;

    while let Some(current) = ids.get(index).copied() {
        ids.extend(
            records
                .iter()
                .filter(|(_, record)| record.parent_id == Some(current))
                .map(|(child_id, _)| *child_id),
        );
        index += 1;
    }

    ids
}

pub(crate) fn save_path_record(
    database: &InMemoryDatabase,
    folder: &Path,
) -> Result<(), PathGatewayError> {
    let mut paths = database.paths.lock()?;
    let parent_id = folder.parent.as_ref().map(|parent| parent.id);

    if paths.iter().any(|(id, record)| {
        parent_id.is_some()
            && *id != folder.id
            && record.parent_id == parent_id
            && record.slug == folder.slug
    }) {
        return Err(FolderAlreadyExistsError.into());
    }

    paths.insert(
        folder.id,
        PathRecord {
            name: folder.path.clone(),
            slug: folder.slug.clone(),
            summary: folder.summary.clone(),
            parent_id,
        },
    );
    Ok(())
}

pub(crate) fn delete_path_records(
    database: &InMemoryDatabase,
    folder_ids: &[Uuid],
) -> Result<(), GatewayError> {
    let feature_ids: Vec<Uuid> = database
        .features
        .rows()?
        .into_iter()
        .filter(|(_, feature)| folder_ids.contains(&feature.path_id))
        .map(|(id, _)| id)
        .collect();
    delete_feature_records(database, &feature_ids)?;
    database
        .paths
        .lock()?
        .retain(|id, _| !folder_ids.contains(id));

    Ok(())
}

pub struct InMemoryPathGateway {
    database: Arc<InMemoryDatabase>,
}

impl InMemoryPathGateway {
    pub(crate) fn new(database: Arc<InMemoryDatabase>) -> Self {
        Self { database }
    }
}

impl PathGateway for InMemoryPathGateway {
    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<Path>> {
        Box::pin(async move {
            let records = self.database.paths.rows()?;

            if !records.contains_key(&id) {
                return Ok(None);
            }

            Ok(Some(path_from_records(id, &records)?))
        })
    }

    fn find_sub_folders<'a>(&'a self, folder: &'a Path) -> GatewayFuture<'a, Vec<Path>> {
        Box::pin(async move {
            let records = self.database.paths.rows()?;
            let mut sub_folders = records
                .iter()
                .filter(|(_, record)| record.parent_id == Some(folder.id))
                .map(|(id, _)| path_from_records(*id, &records))
                .collect::<Result<Vec<_>, _>>()?;
            sub_folders.sort_by_key(|sub_folder| sub_folder.path.to_lowercase());

            Ok(sub_folders)
        })
    }

    fn find_all_of_project_of<'a>(
        &'a self,
        member: &'a ProjectUser,
    ) -> GatewayFuture<'a, Vec<Path>> {
        self.find_all_of_project(&member.project)
    }

    fn find_all_of_project<'a>(&'a self, project: &'a Project) -> GatewayFuture<'a, Vec<Path>> {
        Box::pin(async move {
            let records = self.database.paths.rows()?;
            let Some(root_id) = project.root_path.as_ref().map(|root| root.id) else {
                return Ok(Vec::new());
            };

            Ok(subtree_ids(root_id, &records)
                .into_iter()
                .map(|id| path_from_records(id, &records))
                .collect::<Result<Vec<_>, _>>()?)
        })
    }

    fn save<'a>(&'a self, folder: &'a Path) -> GatewayFuture<'a, ()> {
        Box::pin(async move { save_path_record(&self.database, folder) })
    }

    fn delete<'a>(&'a self, folder: &'a Path) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let records = self.database.paths.rows()?;
            delete_path_records(&self.database, &subtree_ids(folder.id, &records))?;

            Ok(())
        })
    }
}
