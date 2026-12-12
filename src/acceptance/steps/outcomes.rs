use crate::acceptance::world::AcceptanceWorld;
use cucumber::then;

#[then(regex = r"^it succeeds$")]
fn it_succeeds(world: &mut AcceptanceWorld) -> Result<(), String> {
    world.last_call()?.answer().map(|_| ())
}

#[then(regex = r"^it fails because (.+)$")]
fn it_fails_because(world: &mut AcceptanceWorld, reason: String) -> Result<(), String> {
    world.last_call()?.ensure_failed_because(&reason)
}

#[then(regex = r"^(?:I am|they are) denied access$")]
fn denied_access(world: &mut AcceptanceWorld) -> Result<(), String> {
    if world.last_call()?.was_denied_access() {
        Ok(())
    } else {
        Err(format!("Access was not denied: {:?}", world.last_call()?))
    }
}
