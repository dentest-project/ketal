use super::FeatureNews;
use crate::{
    feature_changes::{FeatureChange, subscribe},
    infrastructure::auth::AccessTokenGate,
};
use jsonrpc_usecase::RequestHeaders;
use serde_json::{Value, json};
use tokio::sync::broadcast::{Receiver, error::RecvError};
use uuid::Uuid;

pub struct FeatureFollowing {
    service: AccessTokenGate,
    headers: RequestHeaders,
    feature_id: Uuid,
    changes: Receiver<FeatureChange>,
    is_over: bool,
}

impl FeatureFollowing {
    pub async fn start(
        service: AccessTokenGate,
        headers: RequestHeaders,
        feature_id: Uuid,
    ) -> Result<(Self, FeatureNews), Value> {
        let following = Self {
            service,
            headers,
            feature_id,
            changes: subscribe(),
            is_over: false,
        };
        let feature = following.feature().await?;

        Ok((following, FeatureNews::Following { feature }))
    }

    pub async fn next(&mut self) -> Option<FeatureNews> {
        if self.is_over {
            return None;
        }
        let change = loop {
            match self.changes.recv().await {
                Ok(change) if change.feature_id == self.feature_id => break Some(change),
                Ok(_) => continue,
                Err(RecvError::Lagged(_)) => break None,
                Err(RecvError::Closed) => return None,
            }
        };

        Some(match (change, self.feature().await) {
            (None, Ok(feature)) => FeatureNews::Following { feature },
            (Some(change), Ok(feature)) => FeatureNews::Changed {
                event: change.event,
                author_id: change.author_id,
                feature,
            },
            (change, Err(error)) => {
                self.is_over = true;
                FeatureNews::Unfollowed {
                    event: change
                        .as_ref()
                        .map_or_else(String::new, |change| change.event.clone()),
                    author_id: change.and_then(|change| change.author_id),
                    error,
                }
            }
        })
    }

    async fn feature(&self) -> Result<Value, Value> {
        let request = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "ShowFeature",
            "params": { "featureId": self.feature_id },
        });
        let response = self
            .service
            .handle_value_with_headers(request, self.headers.clone())
            .await
            .unwrap_or(Value::Null);

        match (response.get("result"), response.get("error")) {
            (Some(feature), _) => Ok(feature.clone()),
            (_, Some(error)) => Err(error.clone()),
            _ => Err(json!({ "code": -32603, "message": "Internal error" })),
        }
    }
}
