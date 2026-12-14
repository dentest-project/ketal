use super::FeatureEventPayload;
use crate::business::{
    entities::{
        domain_fixture::DomainFixture,
        feature::{
            Feature, FeatureEvent, FeatureEventBuilder, FeatureEventProcessor,
            FeatureProjectionContext, feature_event_processor::FeatureProjection,
        },
        user::User,
    },
    error::{FixtureAlreadyUsedInFeatureError, UnexpectedError},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UseFixtureInFeaturePayload {
    fixture_id: Uuid,
}

pub struct UseFixtureInFeatureProcessor;

impl FeatureEventProcessor for UseFixtureInFeatureProcessor {
    type Payload = UseFixtureInFeaturePayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &UseFixtureInFeaturePayload,
        context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        if let Some(fixture) = context.fixture(payload.fixture_id)
            && !feature.uses_fixture(fixture.id)
        {
            feature.fixtures.push(fixture);
        }

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn use_fixture(
        &self,
        fixture: &DomainFixture,
        author: &User,
    ) -> Result<FeatureEvent, FixtureAlreadyUsedInFeatureError> {
        if self.uses_fixture(fixture.id) {
            return Err(FixtureAlreadyUsedInFeatureError);
        }

        Ok(FeatureEventBuilder::between(self, author).recording(
            FeatureEventPayload::UseFixtureInFeature(UseFixtureInFeaturePayload {
                fixture_id: fixture.id,
            }),
        ))
    }

    pub(crate) fn use_linked_fixture(
        &self,
        fixture: &DomainFixture,
        author: &User,
    ) -> Option<FeatureEvent> {
        self.use_fixture(fixture, author).ok()
    }

    pub(in crate::business::entities::feature) fn uses_fixture(&self, fixture_id: Uuid) -> bool {
        self.fixtures.iter().any(|used| used.id == fixture_id)
    }
}
