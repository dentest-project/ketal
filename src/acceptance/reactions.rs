use crate::business::reactions::FeatureProjector;
use serde_json::Value;
use uuid::Uuid;

const EVENTS_PROJECTING_FEATURES: [&str; 6] = [
    "DidCreateFeature",
    "DidRenameFeature",
    "DidMoveFeature",
    "DidMarkFeatureReadyToDev",
    "DidMarkFeatureLive",
    "DidReturnFeatureToDraft",
];

pub(crate) struct Reactions {
    feature_projector: FeatureProjector,
}

impl Reactions {
    pub(crate) fn wired() -> Self {
        Self {
            feature_projector: FeatureProjector::default(),
        }
    }

    pub(crate) async fn react_to(&self, use_case: &str, answer: &Value) -> Result<(), String> {
        let event = format!("Did{use_case}");
        if !EVENTS_PROJECTING_FEATURES.contains(&event.as_str()) {
            return Ok(());
        }
        let feature_id = answer
            .get("id")
            .and_then(Value::as_str)
            .and_then(|id| Uuid::parse_str(id).ok())
            .ok_or_else(|| format!("{event} carries no feature: {answer}"))?;

        self.feature_projector
            .execute(feature_id)
            .await
            .map_err(|error| format!("{event} could not project the feature: {error}"))
    }
}
