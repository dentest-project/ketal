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
pub struct FillTableParameterPayload {
    scenario_step_id: Uuid,
    content: Vec<Vec<String>>,
    header_row: bool,
    header_column: bool,
}

pub struct FillTableParameterProcessor;

impl FeatureEventProcessor for FillTableParameterProcessor {
    type Payload = FillTableParameterPayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &FillTableParameterPayload,
        _context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        if let Some(scenario_step) = feature.scenario_step_mut(payload.scenario_step_id) {
            for parameter in &mut scenario_step.parameters {
                if let StepParameter::Table {
                    content,
                    header_row,
                    header_column,
                    ..
                } = parameter
                {
                    content.clone_from(&payload.content);
                    *header_row = payload.header_row;
                    *header_column = payload.header_column;
                }
            }
        }

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn fill_table_parameter(
        &self,
        scenario_step: &ScenarioStep,
        content: Vec<Vec<String>>,
        header_row: bool,
        header_column: bool,
        author: &User,
    ) -> Result<FeatureEvent, StepParameterNotFoundError> {
        if !scenario_step
            .parameters
            .iter()
            .any(|parameter| matches!(parameter, StepParameter::Table { .. }))
        {
            return Err(StepParameterNotFoundError);
        }

        Ok(FeatureEventBuilder::between(self, author).recording(
            FeatureEventPayload::FillTableParameter(FillTableParameterPayload {
                scenario_step_id: scenario_step.id,
                content,
                header_row,
                header_column,
            }),
        ))
    }
}
