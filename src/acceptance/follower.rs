use super::use_case_call::ACTOR_HEADER;
use crate::infrastructure::live::{FeatureFollowing, FeatureNews};
use jsonrpc_usecase::{JsonRpcService, RequestHeaders};
use serde_json::Value;
use std::time::Duration;
use tokio::time::timeout;
use uuid::Uuid;

const PATIENCE: Duration = Duration::from_secs(5);
const SILENCE: Duration = Duration::from_millis(300);

pub(crate) struct Follower {
    following: Result<FeatureFollowing, Value>,
    feature: Option<Value>,
}

impl Follower {
    pub(crate) async fn start(service: JsonRpcService, actor: String, feature_id: Uuid) -> Self {
        let headers = RequestHeaders::new([(ACTOR_HEADER.to_owned(), actor)]);
        match FeatureFollowing::start(service, headers, feature_id).await {
            Ok((following, FeatureNews::Following { feature })) => Self {
                following: Ok(following),
                feature: Some(feature),
            },
            Ok((following, _)) => Self {
                following: Ok(following),
                feature: None,
            },
            Err(error) => Self {
                following: Err(error),
                feature: None,
            },
        }
    }

    pub(crate) fn feature(&self) -> Result<&Value, String> {
        self.feature
            .as_ref()
            .ok_or_else(|| "No feature was received".to_owned())
    }

    pub(crate) fn refusal(&self) -> Result<&Value, String> {
        match &self.following {
            Err(error) => Ok(error),
            Ok(_) => Err("The feature could be followed".to_owned()),
        }
    }

    pub(crate) async fn next_news(&mut self) -> Result<FeatureNews, String> {
        let following = self
            .following
            .as_mut()
            .map_err(|error| format!("The feature could not be followed: {error}"))?;
        let news = timeout(PATIENCE, following.next())
            .await
            .map_err(|_| "Nothing was received".to_owned())?
            .ok_or_else(|| "The following is over".to_owned())?;
        if let FeatureNews::Following { feature } | FeatureNews::Changed { feature, .. } = &news {
            self.feature = Some(feature.clone());
        }

        Ok(news)
    }

    pub(crate) async fn ensure_told_nothing(&mut self) -> Result<(), String> {
        let following = self
            .following
            .as_mut()
            .map_err(|error| format!("The feature could not be followed: {error}"))?;
        match timeout(SILENCE, following.next()).await {
            Err(_) => Ok(()),
            Ok(news) => Err(format!("Something was received: {news:?}")),
        }
    }
}
