use super::FeatureEventPayload;
use crate::business::{
    entities::{
        feature::{
            Feature, FeatureEvent, FeatureEventBuilder, FeatureEventProcessor,
            FeatureProjectionContext, feature_event_processor::FeatureProjection,
        },
        path::Path,
        user::User,
    },
    error::{FeatureCannotBeMovedToAnotherProjectError, UnexpectedError},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveFeaturePayload {
    folder_id: Uuid,
}

pub struct MoveFeatureProcessor;

impl FeatureEventProcessor for MoveFeatureProcessor {
    type Payload = MoveFeaturePayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &MoveFeaturePayload,
        context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        feature.folder = context.folder(payload.folder_id)?;

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn move_to(
        &self,
        folder: &Path,
        author: &User,
    ) -> Result<FeatureEvent, FeatureCannotBeMovedToAnotherProjectError> {
        self.folder
            .ensure_belongs_to_same_project_as(folder)
            .map_err(|_| FeatureCannotBeMovedToAnotherProjectError)?;

        Ok(
            FeatureEventBuilder::between(self, author).recording(FeatureEventPayload::MoveFeature(
                MoveFeaturePayload {
                    folder_id: folder.id,
                },
            )),
        )
    }
}
