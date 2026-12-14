#![cfg(test)]

use crate::business::entities::project_user::ProjectUser;
use crate::business::{
    entities::{
        domain_entity::domain_entity_gateway::{DomainEntityGateway, InMemoryDomainEntityGateway},
        domain_fixture::domain_fixture_gateway::{
            DomainFixtureGateway, InMemoryDomainFixtureGateway,
        },
        feature::{
            Feature, FeatureEvent, FeatureProjectionBuilder, FeatureProjectionContext,
            feature_gateway::{FeatureGateway, FeatureGatewayError, GatewayFuture},
        },
        path::{
            Path,
            path_gateway::{InMemoryPathGateway, PathGateway},
        },
        project::{
            Project,
            project_gateway::{InMemoryProjectGateway, ProjectGateway},
        },
        step::{
            Step,
            step_gateway::{InMemoryStepGateway, StepGateway},
        },
        tag::tag_gateway::{InMemoryTagGateway, TagGateway},
    },
    error::{FeatureAlreadyExistsError, GatewayError, UnexpectedError},
    in_memory_database::InMemoryDatabase,
};
use crate::feature_changes::{FeatureChange, announce};
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone)]
pub(crate) struct FeatureRecord {
    pub(crate) path_id: Uuid,
    title: String,
    slug: String,
}

pub(crate) fn delete_feature_records(
    database: &InMemoryDatabase,
    feature_ids: &[Uuid],
) -> Result<(), GatewayError> {
    database
        .feature_events
        .lock()?
        .retain(|_, event| !feature_ids.contains(&event.feature_id));
    database
        .features
        .lock()?
        .retain(|id, _| !feature_ids.contains(id));
    for feature_id in feature_ids {
        announce(FeatureChange {
            feature_id: *feature_id,
            event: FeatureChange::DELETION.to_owned(),
            author_id: None,
        });
    }

    Ok(())
}

pub struct InMemoryFeatureGateway {
    database: Arc<InMemoryDatabase>,
}

impl InMemoryFeatureGateway {
    pub(crate) fn new(database: Arc<InMemoryDatabase>) -> Self {
        Self { database }
    }

    async fn project_context_of(
        &self,
        folder_id: Uuid,
    ) -> Result<FeatureProjectionContext, FeatureGatewayError> {
        let folder = InMemoryPathGateway::new(self.database.clone())
            .find_one_by_id(folder_id)
            .await?
            .ok_or(UnexpectedError)?;
        let project = InMemoryProjectGateway::new(self.database.clone())
            .find_one_by_folder(&folder)
            .await?
            .ok_or(UnexpectedError)?;

        self.context_of(&project).await
    }

    async fn context_of(
        &self,
        project: &Project,
    ) -> Result<FeatureProjectionContext, FeatureGatewayError> {
        Ok(FeatureProjectionContext::of_project(
            InMemoryPathGateway::new(self.database.clone())
                .find_all_of_project(project)
                .await?,
            InMemoryStepGateway::new(self.database.clone())
                .find_by_project(project)
                .await?,
            InMemoryTagGateway::new(self.database.clone())
                .find_by_project(project)
                .await?,
        )
        .with_domain_model(
            InMemoryDomainEntityGateway::new(self.database.clone())
                .find_by_project(project)
                .await?,
            InMemoryDomainFixtureGateway::new(self.database.clone())
                .find_by_project(project)
                .await?,
        ))
    }

    async fn projections(
        &self,
        folder_id: Uuid,
        feature_ids: &[Uuid],
    ) -> Result<Vec<Feature>, FeatureGatewayError> {
        if feature_ids.is_empty() {
            return Ok(Vec::new());
        }
        let context = self.project_context_of(folder_id).await?;

        self.replayed(&context, feature_ids)
    }

    fn replayed(
        &self,
        context: &FeatureProjectionContext,
        feature_ids: &[Uuid],
    ) -> Result<Vec<Feature>, FeatureGatewayError> {
        let events = self.database.feature_events.rows()?;

        feature_ids
            .iter()
            .map(|feature_id| {
                let stream: Vec<FeatureEvent> = events
                    .values()
                    .filter(|event| event.feature_id == *feature_id)
                    .cloned()
                    .collect();

                Ok(FeatureProjectionBuilder::replaying(&stream, context).build()?)
            })
            .collect()
    }

    fn sorted_ids_of(records: Vec<(Uuid, FeatureRecord)>) -> Vec<Uuid> {
        let mut records = records;
        records.sort_by(|(left_id, left), (right_id, right)| {
            left.title
                .to_lowercase()
                .cmp(&right.title.to_lowercase())
                .then(left_id.cmp(right_id))
        });

        records.into_iter().map(|(id, _)| id).collect()
    }
}

impl FeatureGateway for InMemoryFeatureGateway {
    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<Feature>> {
        Box::pin(async move {
            let folder_id = self
                .database
                .feature_events
                .rows()?
                .into_values()
                .filter(|event| event.feature_id == id)
                .min_by_key(|event| event.id)
                .and_then(|event| serde_json::to_value(&event.payload).ok())
                .and_then(|payload| {
                    payload
                        .pointer("/payload/folderId")
                        .and_then(serde_json::Value::as_str)
                        .and_then(|folder_id| Uuid::parse_str(folder_id).ok())
                });

            match folder_id {
                Some(folder_id) => Ok(self.projections(folder_id, &[id]).await?.pop()),
                None => Ok(None),
            }
        })
    }

    fn find_by_folder<'a>(&'a self, folder: &'a Path) -> GatewayFuture<'a, Vec<Feature>> {
        Box::pin(async move {
            let feature_ids = Self::sorted_ids_of(
                self.database
                    .features
                    .rows()?
                    .into_iter()
                    .filter(|(_, record)| record.path_id == folder.id)
                    .collect(),
            );

            self.projections(folder.id, &feature_ids).await
        })
    }

    fn find_in_folder_of<'a>(&'a self, feature: &'a Feature) -> GatewayFuture<'a, Vec<Feature>> {
        self.find_by_folder(&feature.folder)
    }

    fn find_by_project_of<'a>(
        &'a self,
        member: &'a ProjectUser,
    ) -> GatewayFuture<'a, Vec<Feature>> {
        self.find_by_project(&member.project)
    }

    fn find_by_project<'a>(&'a self, project: &'a Project) -> GatewayFuture<'a, Vec<Feature>> {
        Box::pin(async move {
            let context = self.context_of(project).await?;
            let folder_ids = context.folder_ids();
            let feature_ids = Self::sorted_ids_of(
                self.database
                    .features
                    .rows()?
                    .into_iter()
                    .filter(|(_, record)| folder_ids.contains(&record.path_id))
                    .collect(),
            );

            self.replayed(&context, &feature_ids)
        })
    }

    fn find_using_step<'a>(&'a self, step: &'a Step) -> GatewayFuture<'a, Vec<Feature>> {
        Box::pin(async move {
            let step_id = step.id.to_string();
            let events = self.database.feature_events.rows()?;
            let mut features = Vec::new();
            for (id, record) in self.database.features.rows()? {
                let uses_step = events.values().any(|event| {
                    event.feature_id == id
                        && serde_json::to_string(&event.payload)
                            .is_ok_and(|payload| payload.contains(&step_id))
                });
                if uses_step {
                    features.extend(self.projections(record.path_id, &[id]).await?);
                }
            }

            Ok(features)
        })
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
                },
            );
            Ok(())
        })
    }

    fn record<'a>(&'a self, event: &'a FeatureEvent) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            self.database
                .feature_events
                .lock()?
                .insert(event.id, event.clone());
            announce(FeatureChange {
                feature_id: event.feature_id,
                event: event.name()?,
                author_id: event.author_id,
            });

            Ok(())
        })
    }

    fn find_history_of<'a>(&'a self, feature: &'a Feature) -> GatewayFuture<'a, Vec<FeatureEvent>> {
        Box::pin(async move {
            Ok(self
                .database
                .feature_events
                .rows()?
                .into_values()
                .filter(|event| event.feature_id == feature.id)
                .collect())
        })
    }

    fn delete<'a>(&'a self, feature: &'a Feature) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            delete_feature_records(&self.database, &[feature.id])?;

            Ok(())
        })
    }
}
