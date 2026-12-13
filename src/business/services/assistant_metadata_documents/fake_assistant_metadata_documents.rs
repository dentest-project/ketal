#![cfg(test)]

use super::{AssistantMetadataDocuments, MetadataFuture};
use crate::business::{entities::assistant::Assistant, error::InvalidAssistantMetadataError};
use std::{collections::HashMap, sync::Mutex};

#[derive(Default)]
pub(crate) struct FakeAssistantMetadataDocuments {
    published: Mutex<HashMap<String, Assistant>>,
}

impl FakeAssistantMetadataDocuments {
    pub(crate) fn publish(&self, address: &str, assistant: Assistant) {
        if let Ok(mut published) = self.published.lock() {
            published.insert(address.to_owned(), assistant);
        }
    }
}

impl AssistantMetadataDocuments for FakeAssistantMetadataDocuments {
    fn fetch<'a>(&'a self, address: &'a str) -> MetadataFuture<'a> {
        Box::pin(async move {
            self.published
                .lock()
                .map_err(|_| InvalidAssistantMetadataError)?
                .get(address)
                .cloned()
                .ok_or(InvalidAssistantMetadataError)
        })
    }
}
