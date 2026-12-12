use super::table_of;
use crate::acceptance::world::AcceptanceWorld;
use cucumber::{gherkin::Step, then};

#[then(regex = r"^the answer (?:contains|shows):$")]
fn the_answer_contains(world: &mut AcceptanceWorld, step: &Step) -> Result<(), String> {
    world.answer()?.ensure_contains(table_of(step)?)
}

#[then(regex = r"^the answer lists:$")]
fn the_answer_lists(world: &mut AcceptanceWorld, step: &Step) -> Result<(), String> {
    world.answer()?.ensure_lists(table_of(step)?)
}

#[then(regex = r"^the answer lists nothing$")]
fn the_answer_lists_nothing(world: &mut AcceptanceWorld) -> Result<(), String> {
    world.answer()?.ensure_lists_nothing()
}
