use super::FeatureEventPayload;
use crate::business::{
    entities::{
        feature::{
            Feature, FeatureEvent, FeatureEventBuilder, FeatureEventProcessor,
            FeatureProjectionContext, ScenarioStep, StepParameter,
            feature_event_processor::FeatureProjection,
        },
        user::User,
    },
    error::{FixtureNotSuitedToParameterError, StepParameterNotFoundError, UnexpectedError},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FillInlineParameterPayload {
    scenario_step_id: Uuid,
    step_part_id: Uuid,
    content: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fixture_id: Option<Uuid>,
}

pub struct FillInlineParameterProcessor;

impl FeatureEventProcessor for FillInlineParameterProcessor {
    type Payload = FillInlineParameterPayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &FillInlineParameterPayload,
        _context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        if let Some(scenario_step) = feature.scenario_step_mut(payload.scenario_step_id) {
            for parameter in &mut scenario_step.parameters {
                if let StepParameter::Inline {
                    step_part_id,
                    content,
                    fixture_id,
                    ..
                } = parameter
                    && *step_part_id == payload.step_part_id
                {
                    content.clone_from(&payload.content);
                    *fixture_id = payload.fixture_id;
                }
            }
        }

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn fill_inline_parameter(
        &self,
        scenario_step: &ScenarioStep,
        step_part_id: Uuid,
        content: String,
        fixture_id: Option<Uuid>,
        author: &User,
    ) -> Result<FeatureEvent, StepParameterNotFoundError> {
        let fills_a_parameter = scenario_step.parameters.iter().any(|parameter| {
            matches!(parameter, StepParameter::Inline { step_part_id: part_id, .. } if *part_id == step_part_id)
        });
        if !fills_a_parameter {
            return Err(StepParameterNotFoundError);
        }

        Ok(FeatureEventBuilder::between(self, author).recording(
            FeatureEventPayload::FillInlineParameter(FillInlineParameterPayload {
                scenario_step_id: scenario_step.id,
                step_part_id,
                content: fixture_id
                    .and_then(|fixture_id| {
                        self.fixture_value(
                            fixture_id,
                            scenario_step.step.fixture_element_of(step_part_id),
                        )
                    })
                    .unwrap_or(content),
                fixture_id,
            }),
        ))
    }

    pub(crate) fn ensure_inline_parameter_takes(
        &self,
        scenario_step: &ScenarioStep,
        step_part_id: Uuid,
        fixture_id: Option<Uuid>,
    ) -> Result<(), FixtureNotSuitedToParameterError> {
        let fits = fixture_id.is_none_or(|fixture_id| {
            self.fixture_value(
                fixture_id,
                scenario_step.step.fixture_element_of(step_part_id),
            )
            .is_some()
        });
        if fits {
            Ok(())
        } else {
            Err(FixtureNotSuitedToParameterError)
        }
    }
}
