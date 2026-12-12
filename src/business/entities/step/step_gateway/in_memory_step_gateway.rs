#![cfg(test)]

use crate::business::{
    entities::{
        project::{Project, project_gateway::in_memory_project_gateway::project_from_record},
        step::{
            Step, StepExtraParamType, StepPart, StepTableColumn, StepType,
            step_gateway::{GatewayFuture, StepGateway},
        },
        tag::tag_gateway::in_memory_tag_gateway::tag_from_record,
    },
    error::UnexpectedError,
    in_memory_database::InMemoryDatabase,
};
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone)]
pub(crate) struct StepRecord {
    pub(crate) project_id: Uuid,
    kind: StepType,
    extra_param_type: StepExtraParamType,
    extra_param_template: Option<Vec<StepTableColumn>>,
    parts: Vec<StepPart>,
    tag_ids: Vec<Uuid>,
}

#[derive(Clone)]
pub(crate) struct StepUsageRecord {
    pub(crate) step_id: Uuid,
    pub(crate) part_ids: Vec<Uuid>,
}

pub struct InMemoryStepGateway {
    database: Arc<InMemoryDatabase>,
}

impl InMemoryStepGateway {
    pub(crate) fn new(database: Arc<InMemoryDatabase>) -> Self {
        Self { database }
    }

    fn step_from_record(&self, id: Uuid, record: StepRecord) -> Result<Step, UnexpectedError> {
        let project =
            project_from_record(&self.database, record.project_id).map_err(|_| UnexpectedError)?;
        let tags = self.database.tags.rows().map_err(|_| UnexpectedError)?;

        Ok(Step {
            id,
            kind: record.kind,
            extra_param_type: record.extra_param_type,
            extra_param_template: record.extra_param_template,
            parts: record.parts,
            tags: record
                .tag_ids
                .iter()
                .filter_map(|tag_id| {
                    tags.get(tag_id)
                        .cloned()
                        .map(|tag| tag_from_record(*tag_id, tag, &project))
                })
                .collect(),
            project,
        })
    }
}

impl StepGateway for InMemoryStepGateway {
    fn find_one_by_id(&self, id: Uuid) -> GatewayFuture<'_, Option<Step>> {
        Box::pin(async move {
            Ok(self
                .database
                .steps
                .rows()?
                .remove(&id)
                .map(|record| self.step_from_record(id, record))
                .transpose()?)
        })
    }

    fn find_by_project<'a>(&'a self, project: &'a Project) -> GatewayFuture<'a, Vec<Step>> {
        Box::pin(async move {
            let mut steps = self
                .database
                .steps
                .rows()?
                .into_iter()
                .filter(|(_, record)| record.project_id == project.id)
                .map(|(id, record)| self.step_from_record(id, record))
                .collect::<Result<Vec<_>, _>>()?;
            steps.sort_by(Step::compare_for_listing);

            Ok(steps)
        })
    }

    fn find_parts_used_in_scenarios<'a>(&'a self, step: &'a Step) -> GatewayFuture<'a, Vec<Uuid>> {
        Box::pin(async move {
            Ok(self
                .database
                .step_usages
                .rows()?
                .into_values()
                .filter(|usage| usage.step_id == step.id)
                .flat_map(|usage| usage.part_ids)
                .collect())
        })
    }

    fn save<'a>(&'a self, step: &'a Step) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            self.database.steps.lock()?.insert(
                step.id,
                StepRecord {
                    project_id: step.project.id,
                    kind: step.kind,
                    extra_param_type: step.extra_param_type,
                    extra_param_template: step.extra_param_template.clone(),
                    parts: step.parts.clone(),
                    tag_ids: step.tags.iter().map(|tag| tag.id).collect(),
                },
            );

            Ok(())
        })
    }

    fn delete<'a>(&'a self, step: &'a Step) -> GatewayFuture<'a, ()> {
        Box::pin(async move {
            self.database
                .step_usages
                .lock()?
                .retain(|_, usage| usage.step_id != step.id);
            self.database.steps.lock()?.remove(&step.id);

            Ok(())
        })
    }
}
