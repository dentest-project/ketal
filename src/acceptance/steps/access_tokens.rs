use super::{rows_of, table_of};
use crate::{
    acceptance::{
        use_case_call::{ANSWERED, meaning_of},
        world::AcceptanceWorld,
    },
    business::entities::access_token::AccessTokenLifetime,
};
use chrono::{DateTime, Duration, Utc};
use cucumber::{gherkin::Step, given, then, when};
use serde_json::Value;

const TOLERANCE_IN_MINUTES: i64 = 5;

#[given(
    regex = r#"^(\S+) has the access token "(.+?)" named "(.+?)", to (read|read and write)(, without expiry|, that expired (\d+) minutes ago)?$"#
)]
async fn has_access_token(
    world: &mut AcceptanceWorld,
    username: String,
    secret: String,
    name: String,
    scopes: String,
    ending: String,
    expired_minutes_ago: String,
) -> Result<(), String> {
    let lifetime = (ending == ", without expiry").then_some(AccessTokenLifetime::NoExpiry);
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
        .create_access_token(
            &username,
            &secret,
            &name,
            &scopes,
            lifetime,
            expired_minutes_ago,
        )
        .await
}

#[given(regex = r#"^the agent (\S+) follows the feature "(.+)" with the access token "(.+)"$"#)]
async fn agent_follows_the_feature(
    world: &mut AcceptanceWorld,
    agent: String,
    feature: String,
    access_token: String,
) -> Result<(), String> {
    world
        .follow_with_access_token(agent, &feature, &access_token)
        .await
}

#[when(regex = r#"^an agent uses the access token "(.+)" to (.+?)(?: with)?:?$"#)]
async fn an_agent_uses_the_access_token(
    world: &mut AcceptanceWorld,
    step: &Step,
    access_token: String,
    action: String,
) -> Result<(), String> {
    world
        .call_with_access_token(&access_token, &action, rows_of(step))
        .await
}

#[when(regex = r#"^an agent holding the access token "(.+)" asks at once to:$"#)]
async fn an_agent_asks_at_once(
    world: &mut AcceptanceWorld,
    step: &Step,
    access_token: String,
) -> Result<(), String> {
    let actions: Vec<String> = table_of(step)?
        .iter()
        .filter_map(|row| row.first().cloned())
        .collect();

    world
        .call_together_with_access_token(&access_token, &actions)
        .await
}

#[then(regex = r"^the requests ended like this:$")]
fn the_requests_ended(world: &mut AcceptanceWorld, step: &Step) -> Result<(), String> {
    let expected = table_of(step)?;
    let endings = world.endings();
    let matches = expected.len() == endings.len()
        && expected.iter().zip(endings).all(|(row, (action, ending))| {
            matches!(row.as_slice(), [expected_action, expected_ending]
                if expected_action == action && means(expected_ending, ending))
        });

    if matches {
        Ok(())
    } else {
        Err(format!("The requests ended like this: {endings:?}"))
    }
}

#[then(regex = r"^the answer shows no token$")]
fn the_answer_shows_no_token(world: &mut AcceptanceWorld) -> Result<(), String> {
    let answer = world.last_call()?.answer()?;
    let shows_token = answer
        .as_array()
        .ok_or_else(|| format!("The answer is not a list: {answer}"))?
        .iter()
        .any(|access_token| access_token.get("token").is_some());

    if shows_token {
        Err(format!("A token is shown: {answer}"))
    } else {
        Ok(())
    }
}

#[then(regex = r"^the access token expires in (\d+) days$")]
fn the_new_access_token_expires(world: &mut AcceptanceWorld, days: i64) -> Result<(), String> {
    let access_token = world.last_call()?.answer()?;

    ensure_happens_around(access_token, "expiresAt", Duration::days(days))
}

#[then(regex = r#"^the access token "(.+)" expires in (\d+) days$"#)]
fn the_access_token_expires(
    world: &mut AcceptanceWorld,
    name: String,
    days: i64,
) -> Result<(), String> {
    ensure_happens_around(listed(world, &name)?, "expiresAt", Duration::days(days))
}

#[then(regex = r#"^the access token "(.+)" never expires$"#)]
fn the_access_token_never_expires(world: &mut AcceptanceWorld, name: String) -> Result<(), String> {
    ensure_never_happens(listed(world, &name)?, "expiresAt")
}

#[then(regex = r#"^the access token "(.+)" is expired$"#)]
fn the_access_token_is_expired(world: &mut AcceptanceWorld, name: String) -> Result<(), String> {
    let access_token = listed(world, &name)?;

    if time_of(access_token, "expiresAt")? < Utc::now() {
        Ok(())
    } else {
        Err(format!("The access token is not expired: {access_token}"))
    }
}

#[then(regex = r#"^the access token "(.+)" was used moments ago$"#)]
fn the_access_token_was_used(world: &mut AcceptanceWorld, name: String) -> Result<(), String> {
    ensure_happens_around(listed(world, &name)?, "lastUsedAt", Duration::zero())
}

#[then(regex = r#"^the access token "(.+)" was never used$"#)]
fn the_access_token_was_never_used(
    world: &mut AcceptanceWorld,
    name: String,
) -> Result<(), String> {
    ensure_never_happens(listed(world, &name)?, "lastUsedAt")
}

fn listed<'a>(world: &'a AcceptanceWorld, name: &str) -> Result<&'a Value, String> {
    let answer = world.last_call()?.answer()?;

    answer
        .as_array()
        .ok_or_else(|| format!("The answer is not a list: {answer}"))?
        .iter()
        .find(|access_token| access_token.get("name").and_then(Value::as_str) == Some(name))
        .ok_or_else(|| format!("No access token is named {name}: {answer}"))
}

fn ensure_happens_around(
    access_token: &Value,
    field: &str,
    from_now: Duration,
) -> Result<(), String> {
    let distance = time_of(access_token, field)? - (Utc::now() + from_now);

    if distance.num_minutes().abs() <= TOLERANCE_IN_MINUTES {
        Ok(())
    } else {
        Err(format!("Unexpected {field}: {access_token}"))
    }
}

fn ensure_never_happens(access_token: &Value, field: &str) -> Result<(), String> {
    match access_token.get(field) {
        Some(Value::Null) => Ok(()),
        _ => Err(format!("Unexpected {field}: {access_token}")),
    }
}

fn time_of(access_token: &Value, field: &str) -> Result<DateTime<Utc>, String> {
    access_token
        .get(field)
        .and_then(Value::as_str)
        .and_then(|time| DateTime::parse_from_rfc3339(time).ok())
        .map(|time| time.with_timezone(&Utc))
        .ok_or_else(|| format!("The access token has no {field}: {access_token}"))
}

fn means(expected: &str, ending: &str) -> bool {
    if expected == ANSWERED || ending == ANSWERED {
        expected == ending
    } else {
        meaning_of(expected) == meaning_of(ending)
    }
}
