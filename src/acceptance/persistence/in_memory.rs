use crate::{
    business::entities::step::step_gateway::in_memory_step_gateway::StepUsageRecord,
    wiring::ScenarioStorage,
};
use std::sync::Arc;
use uuid::Uuid;

pub(super) fn prepare_thread() {}

pub(super) fn max_concurrent_scenarios() -> Option<usize> {
    None
}

pub(super) fn new_scenario_storage() -> ScenarioStorage {
    ScenarioStorage::InMemory(Arc::default())
}

pub(super) async fn empty() -> Result<(), String> {
    Ok(())
}

pub(super) fn use_step_in_a_scenario(
    storage: &ScenarioStorage,
    step_id: Uuid,
    param_part_ids: &[Uuid],
) -> Result<(), String> {
    let database = storage
        .in_memory_database()
        .ok_or("The scenario is not stored in memory")?;
    database
        .step_usages
        .lock()
        .map_err(|error| error.to_string())?
        .insert(
            Uuid::new_v4(),
            StepUsageRecord {
                step_id,
                part_ids: param_part_ids.to_vec(),
            },
        );

    Ok(())
}
