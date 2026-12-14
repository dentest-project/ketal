mod access_tokens;
mod accounts;
mod actors;
mod answers;
mod assistant_authorizations;
mod assistants;
mod domain_model;
mod features;
mod folders;
mod following;
mod organizations;
mod outcomes;
mod projects;
mod scenario_steps;
mod tags;
mod use_cases;

use cucumber::gherkin::Step;

fn rows_of(step: &Step) -> Option<&[Vec<String>]> {
    step.table.as_ref().map(|table| table.rows.as_slice())
}

fn text_of(step: &Step) -> Result<&str, String> {
    let text = step
        .docstring
        .as_deref()
        .ok_or_else(|| format!("\"{}\" needs a text", step.value))?;
    let text = text.strip_prefix('\n').unwrap_or(text);

    Ok(text.strip_suffix('\n').unwrap_or(text))
}

fn table_of(step: &Step) -> Result<&[Vec<String>], String> {
    rows_of(step).ok_or_else(|| format!("\"{}\" needs a table", step.value))
}
