use super::FeatureEventPayload;
use crate::business::{
    entities::{
        feature::{
            Feature, FeatureEvent, FeatureEventBuilder, FeatureEventProcessor,
            FeatureProjectionContext, Scenario, ScenarioStep, StepAdverb, StepParameter,
            feature_event_processor::FeatureProjection,
        },
        step::Step,
        user::User,
    },
    error::UnexpectedError,
    services::FakeDataGenerator,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddStepToScenarioPayload {
    scenario_id: Uuid,
    scenario_step_id: Uuid,
    step_id: Uuid,
    position: usize,
    adverb: StepAdverb,
    parameters: Vec<StepParameter>,
}

pub struct AddStepToScenarioProcessor;

impl FeatureEventProcessor for AddStepToScenarioProcessor {
    type Payload = AddStepToScenarioPayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &AddStepToScenarioPayload,
        context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        let Some(step) = context.step(payload.step_id) else {
            return Ok(feature);
        };
        let scenario = feature.scenario_mut(payload.scenario_id)?;
        let position = payload.position.min(scenario.steps.len());
        scenario.steps.insert(
            position,
            ScenarioStep {
                id: payload.scenario_step_id,
                adverb: payload.adverb,
                step,
                parameters: payload.parameters.clone(),
            },
        );

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn add_step_to_scenario(
        &self,
        scenario: &Scenario,
        step: &Step,
        author: &User,
        fake_data: &dyn FakeDataGenerator,
    ) -> FeatureEvent {
        let opening_adverb = step.opening_adverb();
        let (position, opens_its_group) = scenario.best_place_for(opening_adverb);

        FeatureEventBuilder::between(self, author).recording(
            FeatureEventPayload::AddStepToScenario(AddStepToScenarioPayload {
                scenario_id: scenario.id,
                scenario_step_id: Uuid::new_v4(),
                step_id: step.id,
                position,
                adverb: if opens_its_group {
                    opening_adverb
                } else {
                    StepAdverb::And
                },
                parameters: step.default_parameters(fake_data),
            }),
        )
    }
}

impl Scenario {
    fn best_place_for(&self, adverb: StepAdverb) -> (usize, bool) {
        let first = |wanted: StepAdverb| {
            self.steps
                .iter()
                .position(|scenario_step| scenario_step.adverb == wanted)
        };
        let end = self.steps.len();
        let (first_given, first_when, first_then) = (
            first(StepAdverb::Given),
            first(StepAdverb::When),
            first(StepAdverb::Then),
        );

        match adverb {
            StepAdverb::Given => match (first_given, first_when, first_then) {
                (None, _, _) => (0, true),
                (_, Some(when), _) if when > 0 => (when, false),
                (_, _, Some(then)) if then > 0 => (then, false),
                _ => (end, false),
            },
            StepAdverb::When => match first_then {
                Some(then) if then > 0 => (then, first_when.is_none()),
                _ => (end, first_when.is_none()),
            },
            StepAdverb::Then => (end, first_then.is_none()),
            StepAdverb::And | StepAdverb::But => (end, true),
        }
    }
}
