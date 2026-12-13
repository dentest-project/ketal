pub mod tag_builder;
pub mod tag_gateway;
pub mod tag_presenter;

#[cfg(test)]
mod tag_test_stub;

pub use tag_builder::TagBuilder;

use super::project::Project;
use crate::business::error::TagNotFoundError;
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tag {
    pub(super) id: Uuid,
    project: Project,
    pub(in crate::business::entities) name: String,
    color: String,
}

impl Tag {
    pub(crate) fn chosen_among(
        available: &[Tag],
        ids: &[Uuid],
    ) -> Result<Vec<Tag>, TagNotFoundError> {
        let mut chosen: Vec<Tag> = Vec::new();
        for id in ids {
            let tag = available
                .iter()
                .find(|tag| tag.id == *id)
                .ok_or(TagNotFoundError)?;
            if !chosen.contains(tag) {
                chosen.push(tag.clone());
            }
        }

        Ok(chosen)
    }
}
