use super::FeatureEventPayload;
use crate::business::{
    entities::{
        feature::{
            Feature, FeatureEvent, FeatureEventBuilder, FeatureEventProcessor,
            FeatureProjectionContext, Scenario, feature_event_processor::FeatureProjection,
        },
        user::User,
    },
    error::{BackgroundCannotBeDuplicatedError, UnexpectedError},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateScenarioPayload {
    scenario_id: Uuid,
    copy_id: Uuid,
    scenario_step_ids: Vec<Uuid>,
    parameter_ids: Vec<Vec<Uuid>>,
}

pub struct DuplicateScenarioProcessor;

impl FeatureEventProcessor for DuplicateScenarioProcessor {
    type Payload = DuplicateScenarioPayload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &DuplicateScenarioPayload,
        _context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError> {
        let mut feature = projection.created()?;
        let mut copy = feature
            .scenario(payload.scenario_id)
            .map_err(|_| UnexpectedError)?;
        copy.id = payload.copy_id;
        copy.title = format!("{} (copy)", copy.title);
        for (scenario_step, (scenario_step_id, parameter_ids)) in copy
            .steps
            .iter_mut()
            .zip(payload.scenario_step_ids.iter().zip(&payload.parameter_ids))
        {
            scenario_step.id = *scenario_step_id;
            for (parameter, parameter_id) in scenario_step.parameters.iter_mut().zip(parameter_ids)
            {
                parameter.identify_as(*parameter_id);
            }
        }
        feature.scenarios.push(copy);

        Ok(feature)
    }
}

impl Feature {
    pub(crate) fn duplicate_scenario(
        &self,
        scenario: &Scenario,
        author: &User,
    ) -> Result<FeatureEvent, BackgroundCannotBeDuplicatedError> {
        if scenario.background {
            return Err(BackgroundCannotBeDuplicatedError);
        }

        Ok(FeatureEventBuilder::between(self, author).recording(
            FeatureEventPayload::DuplicateScenario(DuplicateScenarioPayload {
                scenario_id: scenario.id,
                copy_id: Uuid::new_v4(),
                scenario_step_ids: scenario.steps.iter().map(|_| Uuid::new_v4()).collect(),
                parameter_ids: scenario
                    .steps
                    .iter()
                    .map(|step| step.parameters.iter().map(|_| Uuid::new_v4()).collect())
                    .collect(),
            }),
        ))
    }
}
