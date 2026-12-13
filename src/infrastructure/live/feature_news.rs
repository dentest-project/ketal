use serde_json::{Value, json};
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq)]
pub enum FeatureNews {
    Following {
        feature: Value,
    },
    Changed {
        event: String,
        author_id: Option<Uuid>,
        feature: Value,
    },
    Unfollowed {
        event: String,
        author_id: Option<Uuid>,
        error: Value,
    },
}

impl FeatureNews {
    pub fn name(&self) -> &str {
        match self {
            Self::Following { .. } => "Following",
            Self::Changed { event, .. } => event,
            Self::Unfollowed { .. } => "Unfollowed",
        }
    }

    pub fn data(&self) -> Value {
        match self {
            Self::Following { feature } => json!({ "feature": feature }),
            Self::Changed {
                author_id, feature, ..
            } => json!({ "authorId": author_id, "feature": feature }),
            Self::Unfollowed {
                event,
                author_id,
                error,
            } => json!({ "event": event, "authorId": author_id, "error": error }),
        }
    }
}
