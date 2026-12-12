mod accounts;
mod actors;
mod answers;
mod domain_model;
mod features;
mod folders;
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

fn table_of(step: &Step) -> Result<&[Vec<String>], String> {
    rows_of(step).ok_or_else(|| format!("\"{}\" needs a table", step.value))
}
