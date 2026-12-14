use super::{
    Feature, FeatureEvent, FeatureEventProcessor, FeatureFixture, events::*,
    feature_event_processor::FeatureProjection,
};
use crate::business::{
    entities::{
        domain_entity::DomainEntity, domain_fixture::DomainFixture, path::Path, step::Step,
        tag::Tag,
    },
    error::UnexpectedError,
};
use uuid::Uuid;

pub struct FeatureProjectionContext {
    folders: Vec<Path>,
    steps: Vec<Step>,
    tags: Vec<Tag>,
    entities: Vec<DomainEntity>,
    fixtures: Vec<DomainFixture>,
}

impl FeatureProjectionContext {
    pub(crate) fn of_project(folders: Vec<Path>, steps: Vec<Step>, tags: Vec<Tag>) -> Self {
        Self {
            folders,
            steps,
            tags,
            entities: Vec::new(),
            fixtures: Vec::new(),
        }
    }

    pub(crate) fn with_domain_model(
        mut self,
        entities: Vec<DomainEntity>,
        fixtures: Vec<DomainFixture>,
    ) -> Self {
        self.entities = entities;
        self.fixtures = fixtures;
        self
    }

    pub(super) fn fixture(&self, id: Uuid) -> Option<FeatureFixture> {
        let fixture = self.fixtures.iter().find(|fixture| fixture.id == id)?;

        FeatureFixture::showing(fixture, &self.entities, &self.fixtures)
    }

    pub(super) fn folder(&self, id: Uuid) -> Result<Path, UnexpectedError> {
        self.folders
            .iter()
            .find(|folder| folder.id == id)
            .cloned()
            .ok_or(UnexpectedError)
    }

    pub(super) fn folder_ids(&self) -> Vec<Uuid> {
        self.folders.iter().map(|folder| folder.id).collect()
    }

    pub(super) fn step(&self, id: Uuid) -> Option<Step> {
        self.steps.iter().find(|step| step.id == id).cloned()
    }

    pub(super) fn tag(&self, id: Uuid) -> Option<Tag> {
        self.tags.iter().find(|tag| tag.id == id).cloned()
    }
}

pub struct FeatureProjectionBuilder<'a> {
    events: &'a [FeatureEvent],
    context: &'a FeatureProjectionContext,
}

impl<'a> FeatureProjectionBuilder<'a> {
    pub(crate) fn replaying(
        events: &'a [FeatureEvent],
        context: &'a FeatureProjectionContext,
    ) -> Self {
        Self { events, context }
    }

    pub(crate) fn build(self) -> Result<Feature, UnexpectedError> {
        let feature_id = self.events.first().ok_or(UnexpectedError)?.feature_id;

        let mut feature = self
            .events
            .iter()
            .try_fold(
                FeatureProjection::NotCreated(feature_id),
                |projection, event| {
                    self.processed(projection, event)
                        .map(|feature| FeatureProjection::Created(Box::new(feature)))
                },
            )?
            .created()?;
        feature.follow_fixtures();

        Ok(feature)
    }

    fn processed(
        &self,
        projection: FeatureProjection,
        event: &FeatureEvent,
    ) -> Result<Feature, UnexpectedError> {
        let context = self.context;

        match &event.payload {
            FeatureEventPayload::CreateFeature(payload) => {
                CreateFeatureProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::ImportLegacyFeature(payload) => {
                ImportLegacyFeatureProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::RenameFeature(payload) => {
                RenameFeatureProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::DescribeFeature(payload) => {
                DescribeFeatureProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::TagFeature(payload) => {
                TagFeatureProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::UntagFeature(payload) => {
                UntagFeatureProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::LinkIssue(payload) => {
                LinkIssueProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::UnlinkIssue(payload) => {
                UnlinkIssueProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::MarkFeatureReadyToDev(payload) => {
                MarkFeatureReadyToDevProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::MarkFeatureLive(payload) => {
                MarkFeatureLiveProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::ReturnFeatureToDraft(payload) => {
                ReturnFeatureToDraftProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::MoveFeature(payload) => {
                MoveFeatureProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::AddScenario(payload) => {
                AddScenarioProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::RenameScenario(payload) => {
                RenameScenarioProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::MoveScenarioUp(payload) => {
                MoveScenarioUpProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::MoveScenarioDown(payload) => {
                MoveScenarioDownProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::DuplicateScenario(payload) => {
                DuplicateScenarioProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::RemoveScenario(payload) => {
                RemoveScenarioProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::TurnScenarioIntoBackground(payload) => {
                TurnScenarioIntoBackgroundProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::TurnBackgroundIntoScenario(payload) => {
                TurnBackgroundIntoScenarioProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::CopyBackgroundFromFeature(payload) => {
                CopyBackgroundFromFeatureProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::TagScenario(payload) => {
                TagScenarioProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::UntagScenario(payload) => {
                UntagScenarioProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::FillExamples(payload) => {
                FillExamplesProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::AddStepToScenario(payload) => {
                AddStepToScenarioProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::MoveStepInScenario(payload) => {
                MoveStepInScenarioProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::RemoveStepFromScenario(payload) => {
                RemoveStepFromScenarioProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::ChangeStepAdverb(payload) => {
                ChangeStepAdverbProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::FillInlineParameter(payload) => {
                FillInlineParameterProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::WriteMultilineParameter(payload) => {
                WriteMultilineParameterProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::FillTableParameter(payload) => {
                FillTableParameterProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::UseFixtureInFeature(payload) => {
                UseFixtureInFeatureProcessor.process(projection, payload, context)
            }
            FeatureEventPayload::StopUsingFixtureInFeature(payload) => {
                StopUsingFixtureInFeatureProcessor.process(projection, payload, context)
            }
        }
    }
}
