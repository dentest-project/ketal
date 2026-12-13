use super::{rows_of, table_of};
use crate::acceptance::world::AcceptanceWorld;
use cucumber::{gherkin::Step, then, when};
use serde_json::Value;

#[when(regex = r"^my assistant wants to (.+?)(?: with)?:?$")]
async fn my_assistant_wants_to(
    world: &mut AcceptanceWorld,
    step: &Step,
    action: String,
) -> Result<(), String> {
    world.ask_assistant(None, &action, rows_of(step)).await
}

#[when(regex = r"^(\S+)'s assistant wants to (.+?)(?: with)?:?$")]
async fn someones_assistant_wants_to(
    world: &mut AcceptanceWorld,
    step: &Step,
    actor: String,
    action: String,
) -> Result<(), String> {
    world
        .ask_assistant(Some(actor), &action, rows_of(step))
        .await
}

#[when(regex = r"^my assistant tries to (.+?)(?: with)?:?$")]
async fn my_assistant_tries_to(
    world: &mut AcceptanceWorld,
    step: &Step,
    action: String,
) -> Result<(), String> {
    world.attempt_with_assistant(&action, rows_of(step)).await
}

#[when(regex = r"^my assistant connects to (read|write|read and write)$")]
async fn my_assistant_connects(world: &mut AcceptanceWorld, scope: String) -> Result<(), String> {
    world.connect_assistant(&scope.replace(" and ", " ")).await
}

#[when(regex = r#"^my assistant asks for the scope "(.+)"$"#)]
async fn my_assistant_asks_for_scope(
    world: &mut AcceptanceWorld,
    scope: String,
) -> Result<(), String> {
    world.ask_scope_for_assistant(&scope).await
}

#[when(regex = r"^my assistant renews its tokens( with the previous refresh token)?$")]
async fn my_assistant_renews_its_tokens(
    world: &mut AcceptanceWorld,
    previous: String,
) -> Result<(), String> {
    world.renew_assistant_tokens(!previous.is_empty()).await
}

#[when(regex = r"^I disconnect my assistant$")]
async fn i_disconnect_my_assistant(world: &mut AcceptanceWorld) -> Result<(), String> {
    world.disconnect_assistant().await
}

#[then(regex = r"^my assistant is asked to authenticate$")]
async fn asked_to_authenticate(world: &mut AcceptanceWorld) -> Result<(), String> {
    world
        .connected_assistant()
        .await?
        .ensure_asked_to_authenticate()
}

#[then(regex = r"^my assistant is asked for the right to write$")]
async fn asked_for_more_rights(world: &mut AcceptanceWorld) -> Result<(), String> {
    world
        .connected_assistant()
        .await?
        .ensure_asked_for_more_rights()
}

#[then(regex = r"^my assistant is told (?:that )?the (.+) is invalid$")]
async fn told_invalid(world: &mut AcceptanceWorld, what: String) -> Result<(), String> {
    world
        .connected_assistant()
        .await?
        .ensure_told_invalid(&what)
}

#[then(regex = r"^my assistant learns how to connect$")]
async fn learns_how_to_connect(world: &mut AcceptanceWorld) -> Result<(), String> {
    world
        .connected_assistant()
        .await?
        .ensure_learns_how_to_connect()
        .await
}

#[when(regex = r"^my assistant looks at its tools$")]
async fn my_assistant_looks_at_its_tools(world: &mut AcceptanceWorld) -> Result<(), String> {
    world.look_at_assistant_tools(None).await
}

#[then(regex = r"^the assistant is offered these tools:$")]
fn offered_tools(world: &mut AcceptanceWorld, step: &Step) -> Result<(), String> {
    for name in names_in(table_of(step)?) {
        world
            .offered_tool(name)
            .ok_or_else(|| format!("{name} is not offered"))?;
    }

    Ok(())
}

#[then(regex = r"^the assistant is not offered these tools:$")]
fn not_offered_tools(world: &mut AcceptanceWorld, step: &Step) -> Result<(), String> {
    match names_in(table_of(step)?).find(|name| world.offered_tool(name).is_some()) {
        Some(name) => Err(format!("{name} is offered")),
        None => Ok(()),
    }
}

#[then(regex = r"^the assistant knows that these tools only read:$")]
fn reading_tools(world: &mut AcceptanceWorld, step: &Step) -> Result<(), String> {
    ensure_reading(world, step, true)
}

#[then(regex = r"^the assistant knows that these tools change things:$")]
fn changing_tools(world: &mut AcceptanceWorld, step: &Step) -> Result<(), String> {
    ensure_reading(world, step, false)
}

#[then(regex = r"^the assistant knows that (\S+) needs:$")]
fn needed_arguments(world: &mut AcceptanceWorld, step: &Step, name: String) -> Result<(), String> {
    let tool = world
        .offered_tool(&name)
        .ok_or_else(|| format!("{name} is not offered"))?;
    let required: Vec<&str> = tool
        .input_schema
        .get("required")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let expected: Vec<&str> = names_in(table_of(step)?).collect();

    if required == expected {
        Ok(())
    } else {
        Err(format!("{name} needs {required:?}"))
    }
}

#[then(regex = r"^the assistant knows what (\S+) is, to use (\S+)$")]
fn known_definition(
    world: &mut AcceptanceWorld,
    definition: String,
    name: String,
) -> Result<(), String> {
    let tool = world
        .offered_tool(&name)
        .ok_or_else(|| format!("{name} is not offered"))?;
    let schema = Value::Object(tool.input_schema.as_ref().clone());

    if schema.pointer(&format!("/$defs/{definition}")).is_none() {
        return Err(format!("{name} does not describe {definition}"));
    }
    if schema.to_string().contains("#/components/") {
        return Err(format!("{name} refers to definitions it does not hold"));
    }

    Ok(())
}

fn ensure_reading(world: &AcceptanceWorld, step: &Step, reading: bool) -> Result<(), String> {
    for name in names_in(table_of(step)?) {
        let tool = world
            .offered_tool(name)
            .ok_or_else(|| format!("{name} is not offered"))?;
        let read_only = tool
            .annotations
            .as_ref()
            .and_then(|annotations| annotations.read_only_hint);
        if read_only != Some(reading) {
            return Err(format!("{name} is read only: {read_only:?}"));
        }
    }

    Ok(())
}

fn names_in(rows: &[Vec<String>]) -> impl Iterator<Item = &str> {
    rows.iter()
        .filter_map(|row| row.first())
        .map(String::as_str)
}
