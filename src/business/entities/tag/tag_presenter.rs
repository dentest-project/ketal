use super::Tag;
use crate::business::usecases::outputs::tag::{TagListOutput, TagOutput};

impl From<&Tag> for TagOutput {
    fn from(tag: &Tag) -> Self {
        Self {
            id: tag.id.to_string(),
            name: tag.name.clone(),
            color: tag.color.clone(),
        }
    }
}

impl From<&[Tag]> for TagListOutput {
    fn from(tags: &[Tag]) -> Self {
        Self(tags.iter().map(TagOutput::from).collect())
    }
}
