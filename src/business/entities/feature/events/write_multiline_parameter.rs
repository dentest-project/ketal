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
pub struct WriteMultilineParameterPayload {
    scenario_step_id: Uuid,
    content: String,
}

pub struct WriteMultilineParameterProcessor;

impl FeatureEventProcessor for WriteMultilineParameterProcessor {
    type Payload = WriteMultilineParameterPayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &WriteMultilineParameterPayload,
        _context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        if let Some(scenario_step) = feature.scenario_step_mut(payload.scenario_step_id) {
            for parameter in &mut scenario_step.parameters {
                if let StepParameter::Multiline { content, .. } = parameter {
                    content.clone_from(&payload.content);
                }
            }
        }

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn write_multiline_parameter(
        &self,
        scenario_step: &ScenarioStep,
        content: String,
        author: &User,
    ) -> Result<FeatureEvent, StepParameterNotFoundError> {
        if !scenario_step
            .parameters
            .iter()
            .any(|parameter| matches!(parameter, StepParameter::Multiline { .. }))
        {
            return Err(StepParameterNotFoundError);
        }

        Ok(FeatureEventBuilder::between(self, author).recording(
            FeatureEventPayload::WriteMultilineParameter(WriteMultilineParameterPayload {
                scenario_step_id: scenario_step.id,
                content,
            }),
        ))
    }
}
