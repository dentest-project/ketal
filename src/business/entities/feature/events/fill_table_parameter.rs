use super::FeatureEventPayload;
use crate::business::{
    entities::{
        feature::{
            Feature, FeatureEvent, FeatureEventBuilder, FeatureEventProcessor,
            FeatureProjectionContext, FixtureCell, ScenarioStep, StepParameter,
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
pub struct FillTableParameterPayload {
    scenario_step_id: Uuid,
    content: Vec<Vec<String>>,
    header_row: bool,
    header_column: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    fixture_cells: Vec<FixtureCell>,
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
                    fixture_cells,
                    ..
                } = parameter
                {
                    content.clone_from(&payload.content);
                    *header_row = payload.header_row;
                    *header_column = payload.header_column;
                    fixture_cells.clone_from(&payload.fixture_cells);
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
        mut content: Vec<Vec<String>>,
        header_row: bool,
        header_column: bool,
        fixture_cells: Vec<FixtureCell>,
        author: &User,
    ) -> Result<FeatureEvent, StepParameterNotFoundError> {
        if !scenario_step
            .parameters
            .iter()
            .any(|parameter| matches!(parameter, StepParameter::Table { .. }))
        {
            return Err(StepParameterNotFoundError);
        }
        for cell in &fixture_cells {
            let element = content
                .first()
                .and_then(|headers| headers.get(cell.column))
                .and_then(|header| scenario_step.step.fixture_element_of_column_headed(header));
            let value = self.fixture_value(cell.fixture_id, element);
            let shown = content
                .get_mut(cell.row)
                .and_then(|row| row.get_mut(cell.column));
            if let (Some(value), Some(shown)) = (value, shown) {
                *shown = value;
            }
        }

        Ok(FeatureEventBuilder::between(self, author).recording(
            FeatureEventPayload::FillTableParameter(FillTableParameterPayload {
                scenario_step_id: scenario_step.id,
                content,
                header_row,
                header_column,
                fixture_cells,
            }),
        ))
    }

    pub(crate) fn ensure_table_takes(
        &self,
        scenario_step: &ScenarioStep,
        content: &[Vec<String>],
        fixture_cells: &[FixtureCell],
    ) -> Result<(), FixtureNotSuitedToParameterError> {
        let fits = fixture_cells.iter().all(|cell| {
            let exists = content
                .get(cell.row)
                .is_some_and(|row| row.len() > cell.column);
            let element = content
                .first()
                .and_then(|headers| headers.get(cell.column))
                .and_then(|header| scenario_step.step.fixture_element_of_column_headed(header));
            let value = self.fixture_value(cell.fixture_id, element);

            exists && value.is_some()
        });
        if fits {
            Ok(())
        } else {
            Err(FixtureNotSuitedToParameterError)
        }
    }
}
