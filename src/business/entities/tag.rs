pub mod tag_builder;
pub mod tag_gateway;
pub mod tag_presenter;

pub use tag_builder::TagBuilder;

use super::project::Project;
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tag {
    pub(super) id: Uuid,
    project: Project,
    name: String,
    color: String,
}
