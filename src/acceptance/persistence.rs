mod in_memory;
#[cfg(feature = "sqlx-acceptance")]
mod sqlx;

use crate::wiring::ScenarioStorage;
use std::cell::Cell;
use uuid::Uuid;

#[derive(Clone, Copy, Debug)]
pub(crate) enum Persistence {
    InMemory,
    #[cfg(feature = "sqlx-acceptance")]
    Sqlx,
}

thread_local! {
    static SELECTED_PERSISTENCE: Cell<Persistence> = const { Cell::new(Persistence::InMemory) };
}

impl Persistence {
    pub(crate) fn select_for_this_thread(self) -> Result<(), String> {
        match self {
            Self::InMemory => in_memory::prepare_thread(),
            #[cfg(feature = "sqlx-acceptance")]
            Self::Sqlx => sqlx::prepare_thread()?,
        }
        SELECTED_PERSISTENCE.with(|selected| selected.set(self));

        Ok(())
    }

    pub(crate) fn selected() -> Self {
        SELECTED_PERSISTENCE.with(Cell::get)
    }

    pub(crate) fn max_concurrent_scenarios(self) -> Option<usize> {
        match self {
            Self::InMemory => in_memory::max_concurrent_scenarios(),
            #[cfg(feature = "sqlx-acceptance")]
            Self::Sqlx => sqlx::max_concurrent_scenarios(),
        }
    }

    pub(crate) fn new_scenario_storage(self) -> ScenarioStorage {
        match self {
            Self::InMemory => in_memory::new_scenario_storage(),
            #[cfg(feature = "sqlx-acceptance")]
            Self::Sqlx => sqlx::new_scenario_storage(),
        }
    }

    pub(crate) async fn use_step_in_a_scenario(
        self,
        storage: &ScenarioStorage,
        step_id: Uuid,
        param_part_ids: &[Uuid],
    ) -> Result<(), String> {
        match self {
            Self::InMemory => in_memory::use_step_in_a_scenario(storage, step_id, param_part_ids),
            #[cfg(feature = "sqlx-acceptance")]
            Self::Sqlx => sqlx::use_step_in_a_scenario(step_id, param_part_ids).await,
        }
    }

    pub(crate) async fn empty(self) -> Result<(), String> {
        match self {
            Self::InMemory => in_memory::empty().await,
            #[cfg(feature = "sqlx-acceptance")]
            Self::Sqlx => sqlx::empty().await,
        }
    }
}
