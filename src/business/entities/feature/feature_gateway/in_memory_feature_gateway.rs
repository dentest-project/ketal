#![cfg(test)]

use crate::business::{
    entities::{
        feature::{
            Feature, FeatureStatus,
            feature_gateway::{FeatureGateway, FeatureGatewayError, GatewayFuture},
        },
        path::{Path, path_gateway::in_memory_path_gateway::path_from_records},
    },
    error::{FeatureAlreadyExistsError, GatewayError},
    in_memory_database::InMemoryDatabase,
};
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone)]
pub(crate) struct FeatureRecord {
    pub(crate) path_id: Uuid,
    title: String,
    slug: String,
    description: String,
    summary: String,
    status: FeatureStatus,
}

pub(crate) fn delete_feature_records(
    database: &InMemoryDatabase,
    feature_ids: &[Uuid],
) -> Result<(), GatewayError> {
    database
        .features
        .lock()?
        .retain(|id, _| !feature_ids.contains(id));

    Ok(())
}

pub struct InMemoryFeatureGateway {
    database: Arc<InMemoryDatabase>,
}

impl InMemoryFeatureGateway {
    pub(crate) fn new(database: Arc<InMemoryDatabase>) -> Self {
        Self { database }
    }

    fn features(
        &self,
        matches: impl Fn(&Uuid, &FeatureRecord) -> bool,
    ) -> Result<Vec<Feature>, FeatureGatewayError> {
        let paths = self.database.paths.rows()?;
        let mut features = self
            .database
            .features
            .rows()?
            .into_iter()
            .filter(|(id, record)| matches(id, record))
            .map(|(id, record)| {
                Ok(Feature {
                    id,
                    folder: path_from_records(record.path_id, &paths)?,
                    title: record.title,
                    slug: record.slug,
                    description: record.description,
                    summary: record.summary,
                    status: record.status,
                })
            })
            .collect::<Result<Vec<_>, FeatureGatewayError>>()?;
        features.sort_by_key(|feature| feature.title.to_lowercase());

        Ok(features)
    }
}

impl FeatureGateway for InMemoryFeatureGateway {
    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<Feature>> {
        Box::pin(async move {
            Ok(self
                .features(|feature_id, _| *feature_id == id)?
                .into_iter()
                .next())
        })
    }

    fn find_by_folder<'a>(&'a self, folder: &'a Path) -> GatewayFuture<'a, Vec<Feature>> {
        Box::pin(async move { self.features(|_, record| record.path_id == folder.id) })
    }

    fn save<'a>(&'a self, feature: &'a Feature) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            let mut features = self.database.features.lock()?;

            if features.iter().any(|(id, record)| {
                *id != feature.id
                    && record.path_id == feature.folder.id
                    && record.slug == feature.slug
            }) {
                return Err(FeatureAlreadyExistsError.into());
            }

            features.insert(
                feature.id,
                FeatureRecord {
                    path_id: feature.folder.id,
                    title: feature.title.clone(),
                    slug: feature.slug.clone(),
                    description: feature.description.clone(),
                    summary: feature.summary.clone(),
                    status: feature.status,
                },
            );
            Ok(())
        })
    }

    fn delete<'a>(&'a self, feature: &'a Feature) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            delete_feature_records(&self.database, &[feature.id])?;

            Ok(())
        })
    }
}
