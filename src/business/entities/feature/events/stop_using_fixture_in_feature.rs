use super::FeatureEventPayload;
use crate::business::{
    entities::{
        feature::{
            Feature, FeatureEvent, FeatureEventBuilder, FeatureEventProcessor,
            FeatureProjectionContext, feature_event_processor::FeatureProjection,
        },
        user::User,
    },
    error::{FixtureNotUsedInFeatureError, UnexpectedError},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StopUsingFixtureInFeaturePayload {
    fixture_id: Uuid,
}

pub struct StopUsingFixtureInFeatureProcessor;

impl FeatureEventProcessor for StopUsingFixtureInFeatureProcessor {
    type Payload = StopUsingFixtureInFeaturePayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &StopUsingFixtureInFeaturePayload,
        _context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        feature.follow_fixtures();
        feature
            .fixtures
            .retain(|fixture| fixture.id != payload.fixture_id);
        feature.follow_fixtures();

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn stop_using_fixture(
        &self,
        fixture_id: Uuid,
        author: &User,
    ) -> Result<FeatureEvent, FixtureNotUsedInFeatureError> {
        self.ensure_uses_fixtures(&[fixture_id])?;

        Ok(FeatureEventBuilder::between(self, author).recording(
            FeatureEventPayload::StopUsingFixtureInFeature(StopUsingFixtureInFeaturePayload {
                fixture_id,
            }),
        ))
    }

    pub(crate) fn ensure_uses_fixtures(
        &self,
        fixture_ids: &[Uuid],
    ) -> Result<(), FixtureNotUsedInFeatureError> {
        if fixture_ids
            .iter()
            .all(|fixture_id| self.uses_fixture(*fixture_id))
        {
            Ok(())
        } else {
            Err(FixtureNotUsedInFeatureError)
        }
    }
}
