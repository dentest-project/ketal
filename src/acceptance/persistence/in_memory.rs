use crate::wiring::ScenarioStorage;
use std::sync::Arc;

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
