use super::rows_of;
use crate::acceptance::world::AcceptanceWorld;
use cucumber::{gherkin::Step, when};

#[when(regex = r"^I (?:want to|ask) (.+?)(?: with)?:?$")]
async fn i_want_to(world: &mut AcceptanceWorld, step: &Step, action: String) -> Result<(), String> {
    world.call(None, &action, rows_of(step)).await
}

#[when(regex = r"^(\S+) wants to (.+?)(?: with)?:?$")]
async fn someone_wants_to(
    world: &mut AcceptanceWorld,
    step: &Step,
    actor: String,
    action: String,
) -> Result<(), String> {
    world.call(Some(actor), &action, rows_of(step)).await
}
