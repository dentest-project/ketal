use crate::acceptance::world::AcceptanceWorld;
use cucumber::{given, when};

#[given(regex = r"^I am signed in as (\S+)$")]
#[when(regex = r"^I sign in as (\S+)$")]
fn signed_in(world: &mut AcceptanceWorld, username: String) {
    world.act_as(Some(username));
}

#[given(regex = r"^I am not signed in$")]
#[when(regex = r"^I sign out$")]
fn signed_out(world: &mut AcceptanceWorld) {
    world.act_as(None);
}
