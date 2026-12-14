use super::FeatureEventPayload;
use crate::business::{
    entities::{
        feature::{
            DEFAULT_DESCRIPTION, Feature, FeatureEvent, FeatureEventBuilder, FeatureEventProcessor,
            FeatureProjectionContext, FeatureStatus, feature_event_processor::FeatureProjection,
        },
        user::User,
    },
    error::UnexpectedError,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateFeaturePayload {
    folder_id: Uuid,
    title: String,
}

pub struct CreateFeatureProcessor;

impl FeatureEventProcessor for CreateFeatureProcessor {
    type Payload = CreateFeaturePayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &CreateFeaturePayload,
        context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let FeatureProjection::NotCreated(id) = projection else {
            return Err(UnexpectedError);
        };

        Ok(Feature {
            id,
            folder: context.folder(payload.folder_id)?,
            title: payload.title.clone(),
            slug: Feature::slug_of(&payload.title),
            description: DEFAULT_DESCRIPTION.to_owned(),
            status: FeatureStatus::Draft,
            tags: Vec::new(),
            issues: Vec::new(),
            scenarios: Vec::new(),
            fixtures: Vec::new(),
        })
    }
}

impl Feature {
    pub(crate) fn creation_by(&self, author: &User) -> FeatureEvent {
        FeatureEventBuilder::between(self, author).recording(FeatureEventPayload::CreateFeature(
            CreateFeaturePayload {
                folder_id: self.folder.id,
                title: self.title.clone(),
            },
        ))
    }
}
