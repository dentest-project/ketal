use super::table_of;
use crate::acceptance::world::AcceptanceWorld;
use cucumber::{gherkin::Step, given};

#[given(regex = r"^(\S+) is registered$")]
async fn registered(world: &mut AcceptanceWorld, username: String) -> Result<(), String> {
    world
        .background()
        .await?
        .register(&username, None, None)
        .await
}

#[given(regex = r"^these people are registered:$")]
async fn people_registered(world: &mut AcceptanceWorld, step: &Step) -> Result<(), String> {
    for row in table_of(step)?.iter().skip(1) {
        let [username, rest @ ..] = row.as_slice() else {
            return Err("Each person needs a username".to_owned());
        };
        world
            .background()
            .await?
            .register(
                username,
                rest.first().map(String::as_str),
                rest.get(1).map(String::as_str),
            )
            .await?;
    }

    Ok(())
}

#[given(
    regex = r#"^(\S+) requested a password reset (\d+) minutes ago and received the code "(.+)"$"#
)]
async fn requested_password_reset(
    world: &mut AcceptanceWorld,
    username: String,
    minutes: u64,
    code: String,
) -> Result<(), String> {
    world
        .background()
        .await?
        .request_password_reset(&username, &code, minutes)
        .await
}
