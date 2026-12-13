use super::FeatureEventPayload;
use crate::business::{
    entities::{
        feature::{
            Feature, FeatureEvent, FeatureEventBuilder, FeatureEventProcessor, FeatureIssue,
            FeatureProjectionContext, feature_event_processor::FeatureProjection,
        },
        organization_issue_tracker::IssueTracker,
        user::User,
    },
    error::{IssueAlreadyLinkedError, UnexpectedError},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkIssuePayload {
    issue_id: Uuid,
    issue_tracker: IssueTracker,
    link: String,
}

pub struct LinkIssueProcessor;

impl FeatureEventProcessor for LinkIssueProcessor {
    type Payload = LinkIssuePayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &LinkIssuePayload,
        _context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        feature.issues.push(FeatureIssue {
            id: payload.issue_id,
            issue_tracker: payload.issue_tracker,
            link: payload.link.clone(),
        });

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn link_issue(
        &self,
        issue_tracker: IssueTracker,
        link: String,
        author: &User,
    ) -> Result<FeatureEvent, IssueAlreadyLinkedError> {
        if self
            .issues
            .iter()
            .any(|issue| issue.issue_tracker == issue_tracker && issue.link == link)
        {
            return Err(IssueAlreadyLinkedError);
        }

        Ok(
            FeatureEventBuilder::between(self, author).recording(FeatureEventPayload::LinkIssue(
                LinkIssuePayload {
                    issue_id: Uuid::new_v4(),
                    issue_tracker,
                    link,
                },
            )),
        )
    }
}
