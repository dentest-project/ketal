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
    error::{StepParameterNotFoundError, UnexpectedError},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FillInlineParameterPayload {
    scenario_step_id: Uuid,
    step_part_id: Uuid,
    content: String,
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
                    ..
                } = parameter
                    && *step_part_id == payload.step_part_id
                {
                    content.clone_from(&payload.content);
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
                content,
            }),
        ))
    }
}
