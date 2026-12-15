mod answer;
mod arguments;
mod assistant;
mod background;
mod domain_model;
mod follower;
mod names;
mod persistence;
mod placeholder;
mod reactions;
mod sentence;
mod steps;
mod use_case_call;
mod world;

use cucumber::{World, writer::Stats};
use persistence::Persistence;
use world::AcceptanceWorld;

#[tokio::test]
async fn business_rules() -> Result<(), String> {
    run_business_rules_with(Persistence::InMemory).await
}

#[cfg(feature = "sqlx-acceptance")]
#[tokio::test]
async fn business_rules_with_sqlx() -> Result<(), String> {
    run_business_rules_with(Persistence::Sqlx).await
}

async fn run_business_rules_with(persistence: Persistence) -> Result<(), String> {
    persistence.select_for_this_thread()?;
    let writer = AcceptanceWorld::cucumber()
        .with_default_cli()
        .max_concurrent_scenarios(persistence.max_concurrent_scenarios())
        .fail_on_skipped()
        .run(concat!(env!("CARGO_MANIFEST_DIR"), "/features"))
        .await;

    if writer.execution_has_failed() || writer.parsing_errors() > 0 {
        return Err(format!(
            "{} failed steps, {} skipped steps, {} parsing errors, {} hook errors",
            writer.failed_steps(),
            writer.skipped_steps(),
            writer.parsing_errors(),
            writer.hook_errors()
        ));
    }

    Ok(())
}
