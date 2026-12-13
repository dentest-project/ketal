#[cfg(test)]
pub mod fake_assistant_metadata_documents;

#[cfg(test)]
pub(crate) use fake_assistant_metadata_documents::FakeAssistantMetadataDocuments;

use crate::business::{entities::assistant::Assistant, error::InvalidAssistantMetadataError};
use std::{future::Future, pin::Pin};

pub type MetadataFuture<'a> =
    Pin<Box<dyn Future<Output = Result<Assistant, InvalidAssistantMetadataError>> + Send + 'a>>;

pub trait AssistantMetadataDocuments: Send + Sync {
    fn fetch<'a>(&'a self, address: &'a str) -> MetadataFuture<'a>;
}
