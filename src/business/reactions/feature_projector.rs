mod default_feature_projector;

use crate::business::{
    entities::feature::feature_gateway::{FeatureGateway, FeatureGatewayError},
    error::UnexpectedError,
    usecases::outputs::feature::FeatureDetailedOutput,
};
use jsonrpc_usecase::{UseCaseEvent, UseCaseEventConsumer};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub struct FeatureProjector {
    feature_gateway: Arc<dyn FeatureGateway>,
}

#[Transactional]
impl FeatureProjector {
    pub(crate) async fn execute(&self, feature_id: Uuid) -> Result<(), FeatureGatewayError> {
        if let Some(feature) = self.feature_gateway.find_one_by_id(feature_id).await? {
            self.feature_gateway.save(&feature).await?;
        }

        Ok(())
    }
}

impl FeatureProjector {
    async fn project(&self, event: &UseCaseEvent) {
        let projected = match feature_id_of(event) {
            Ok(feature_id) => self.execute(feature_id).await,
            Err(error) => Err(error.into()),
        };

        if let Err(error) = projected {
            eprintln!("{} could not project the feature: {error}", event.name());
        }
    }
}

#[UseCaseEventConsumer(event = "DidCreateFeature")]
async fn did_create_feature(event: &UseCaseEvent) {
    FeatureProjector::default().project(event).await;
}

#[UseCaseEventConsumer(event = "DidRenameFeature")]
async fn did_rename_feature(event: &UseCaseEvent) {
    FeatureProjector::default().project(event).await;
}

#[UseCaseEventConsumer(event = "DidMoveFeature")]
async fn did_move_feature(event: &UseCaseEvent) {
    FeatureProjector::default().project(event).await;
}

#[UseCaseEventConsumer(event = "DidMarkFeatureReadyToDev")]
async fn did_mark_feature_ready_to_dev(event: &UseCaseEvent) {
    FeatureProjector::default().project(event).await;
}

#[UseCaseEventConsumer(event = "DidMarkFeatureLive")]
async fn did_mark_feature_live(event: &UseCaseEvent) {
    FeatureProjector::default().project(event).await;
}

#[UseCaseEventConsumer(event = "DidReturnFeatureToDraft")]
async fn did_return_feature_to_draft(event: &UseCaseEvent) {
    FeatureProjector::default().project(event).await;
}

fn feature_id_of(event: &UseCaseEvent) -> Result<Uuid, UnexpectedError> {
    event
        .get_output::<FeatureDetailedOutput>()
        .and_then(|feature| Uuid::parse_str(&feature.id).ok())
        .ok_or(UnexpectedError)
}
