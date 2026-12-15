use super::{table_of, text_of};
use crate::acceptance::{placeholder::placeholder, world::AcceptanceWorld};
use cucumber::{gherkin::Step, then};

#[then(regex = r"^the answer (?:contains|shows):$")]
fn the_answer_contains(world: &mut AcceptanceWorld, step: &Step) -> Result<(), String> {
    world.answer()?.ensure_contains(table_of(step)?)
}

#[then(regex = r"^the answer lists:$")]
fn the_answer_lists(world: &mut AcceptanceWorld, step: &Step) -> Result<(), String> {
    world.answer()?.ensure_lists(table_of(step)?)
}

#[then(regex = r#"^the (.+) of the listed item with the (.+) "(.+)" reads:$"#)]
fn the_listed_item_reads(
    world: &mut AcceptanceWorld,
    step: &Step,
    field: String,
    key: String,
    identifier: String,
) -> Result<(), String> {
    let expected = text_of(step)?;

    world
        .answer()?
        .ensure_listed_item_reads(&key, &identifier, &field, expected)
}

#[then(
    regex = r#"^the (.+) of the listed item with the (.+) "(.+)" reads, where (\S+) stands for the placeholder (\S+):$"#
)]
fn the_listed_item_reads_with_placeholder(
    world: &mut AcceptanceWorld,
    step: &Step,
    field: String,
    key: String,
    identifier: String,
    mark: String,
    name: String,
) -> Result<(), String> {
    let expected = text_of(step)?.replace(&mark, &placeholder(&name));

    world
        .answer()?
        .ensure_listed_item_reads(&key, &identifier, &field, &expected)
}

#[then(
    regex = r"^the description of the answer is the story template with the placeholders (\S+), (\S+) and (\S+)$"
)]
fn the_description_is_the_story_template(
    world: &mut AcceptanceWorld,
    actor: String,
    action: String,
    consequence: String,
) -> Result<(), String> {
    let expected = format!(
        "As an {}\nI want to {}\nSo that {}",
        placeholder(&actor),
        placeholder(&action),
        placeholder(&consequence)
    );

    world.answer()?.ensure_reads("description", &expected)
}

#[then(regex = r#"^the issue "(.+)" (?:reads|has been sent):$"#)]
fn the_issue_reads(world: &mut AcceptanceWorld, step: &Step, link: String) -> Result<(), String> {
    let expected = text_of(step)?;
    let actual = world.description_sent_to_issue(&link)?;

    if actual == expected {
        Ok(())
    } else {
        Err(format!(
            "Expected the issue to read:\n{expected}\n---\ngot:\n{actual}\n---"
        ))
    }
}

#[then(regex = r#"^nothing has been sent to the issue "(.+)"$"#)]
fn nothing_sent_to_issue(world: &mut AcceptanceWorld, link: String) -> Result<(), String> {
    match world.description_sent_to_issue(&link) {
        Ok(description) => Err(format!("The issue received:\n{description}")),
        Err(_) => Ok(()),
    }
}

#[then(regex = r"^the answer lists nothing$")]
fn the_answer_lists_nothing(world: &mut AcceptanceWorld) -> Result<(), String> {
    world.answer()?.ensure_lists_nothing()
}

#[then(regex = r"^the failure details contain:$")]
fn the_failure_details_contain(world: &mut AcceptanceWorld, step: &Step) -> Result<(), String> {
    world.failure_details()?.ensure_contains(table_of(step)?)
}

#[then(regex = r"^the violations are:$")]
fn the_violations_are(world: &mut AcceptanceWorld, step: &Step) -> Result<(), String> {
    world
        .failure_details()?
        .ensure_lists_within("violations", table_of(step)?)
}
