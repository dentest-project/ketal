use crate::acceptance::world::AcceptanceWorld;
use cucumber::given;

#[given(regex = r#"^the assistant "(.+)" is registered, redirecting to "(.+)"$"#)]
async fn registered_assistant(
    world: &mut AcceptanceWorld,
    name: String,
    redirect_uri: String,
) -> Result<(), String> {
    world
        .background()
        .await?
        .register_assistant(&name, &redirect_uri)
        .await
}

#[given(
    regex = r#"^the assistant "(.+)" publishes its metadata at "(.+)", redirecting to "(.+)"$"#
)]
async fn published_assistant(
    world: &mut AcceptanceWorld,
    name: String,
    address: String,
    redirect_uri: String,
) -> Result<(), String> {
    world
        .background()
        .await?
        .publish_assistant_metadata(&name, &address, &redirect_uri);

    Ok(())
}

#[given(
    regex = r#"^the assistant "(.+)" asked (\d+) minutes ago to (.+) through the request "(.+)", with the state "(.+)" and the code challenge "(.+)"$"#
)]
async fn requested_authorization(
    world: &mut AcceptanceWorld,
    assistant: String,
    minutes_ago: u64,
    scopes: String,
    request: String,
    state: String,
    code_challenge: String,
) -> Result<(), String> {
    world
        .background()
        .await?
        .request_assistant_authorization(
            &assistant,
            minutes_ago,
            &scopes,
            &request,
            &state,
            &code_challenge,
        )
        .await
}

#[given(
    regex = r#"^(\S+) approved the request "(.+)" (\d+) minutes ago, which gave the code "(.+)"$"#
)]
async fn approved_authorization(
    world: &mut AcceptanceWorld,
    username: String,
    request: String,
    minutes_ago: u64,
    code: String,
) -> Result<(), String> {
    world
        .background()
        .await?
        .approve_assistant_authorization(&username, &request, minutes_ago, &code)
        .await
}

#[given(
    regex = r#"^(\S+) connected the assistant "(.+)" to (.+?), with the refresh token "(.+?)"(?: that expired (\d+) minutes ago)?$"#
)]
async fn connected_assistant(
    world: &mut AcceptanceWorld,
    username: String,
    assistant: String,
    scopes: String,
    refresh_token: String,
    expired_minutes_ago: String,
) -> Result<(), String> {
    let expired_minutes_ago = match expired_minutes_ago.as_str() {
        "" => None,
        minutes => Some(
            minutes
                .parse()
                .map_err(|error| format!("{minutes} is not a number of minutes: {error}"))?,
        ),
    };

    world
        .background()
        .await?
        .connect_assistant(
            &username,
            &assistant,
            &scopes,
            &refresh_token,
            expired_minutes_ago,
        )
        .await
}
