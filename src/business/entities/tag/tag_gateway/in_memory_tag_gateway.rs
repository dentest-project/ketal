#![cfg(test)]

use crate::business::{
    entities::{
        project::Project,
        tag::{
            Tag,
            tag_gateway::{GatewayFuture, TagGateway},
        },
    },
    in_memory_database::InMemoryDatabase,
};
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone)]
pub(crate) struct TagRecord {
    pub(crate) project_id: Uuid,
    name: String,
    color: String,
}

pub struct InMemoryTagGateway {
    database: Arc<InMemoryDatabase>,
}

impl InMemoryTagGateway {
    pub(crate) fn new(database: Arc<InMemoryDatabase>) -> Self {
        Self { database }
    }
}

impl TagGateway for InMemoryTagGateway {
    fn find_by_project<'a>(&'a self, project: &'a Project) -> GatewayFuture<'a, Vec<Tag>> {
        Box::pin(async move {
            let mut tags: Vec<Tag> = self
                .database
                .tags
                .rows()?
                .into_iter()
                .filter(|(_, record)| record.project_id == project.id)
                .map(|(id, record)| tag_from_record(id, record, project))
                .collect();
            tags.sort_by_key(|tag| tag.name.to_lowercase());

            Ok(tags)
        })
    }

    fn save<'a>(&'a self, tag: &'a Tag) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            self.database.tags.lock()?.insert(
                tag.id,
                TagRecord {
                    project_id: tag.project.id,
                    name: tag.name.clone(),
                    color: tag.color.clone(),
                },
            );

            Ok(())
        })
    }
}

pub(crate) fn tag_from_record(id: Uuid, record: TagRecord, project: &Project) -> Tag {
    Tag {
        id,
        project: project.clone(),
        name: record.name,
        color: record.color,
    }
}
