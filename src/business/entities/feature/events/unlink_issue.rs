use super::FeatureEventPayload;
use crate::business::{
    entities::{
        feature::{
            Feature, FeatureEvent, FeatureEventBuilder, FeatureEventProcessor,
            FeatureProjectionContext, feature_event_processor::FeatureProjection,
        },
        user::User,
    },
    error::{IssueNotFoundError, UnexpectedError},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnlinkIssuePayload {
    issue_id: Uuid,
}

pub struct UnlinkIssueProcessor;

impl FeatureEventProcessor for UnlinkIssueProcessor {
    type Payload = UnlinkIssuePayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &UnlinkIssuePayload,
        _context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        feature.issues.retain(|issue| issue.id != payload.issue_id);

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn unlink_issue(
        &self,
        issue_id: Uuid,
        author: &User,
    ) -> Result<FeatureEvent, IssueNotFoundError> {
        if !self.issues.iter().any(|issue| issue.id == issue_id) {
            return Err(IssueNotFoundError);
        }

        Ok(
            FeatureEventBuilder::between(self, author).recording(FeatureEventPayload::UnlinkIssue(
                UnlinkIssuePayload { issue_id },
            )),
        )
    }
}
