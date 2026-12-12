use crate::{
    business::error::{GatewayError, UnexpectedError},
    database::DATABASE_URL_VARIABLE,
    infrastructure::transaction::{
        manage_transactions_of_this_thread_with, run_in_transaction,
        sqlx_transaction_manager::{SqlxTransactionManager, current_connection},
    },
    wiring::ScenarioStorage,
};
use std::sync::Arc;
use uuid::Uuid;

const TABLES_FROM_DEPENDENTS_TO_DEPENDENCIES: [&str; 28] = [
    "issue",
    "inline_step_param",
    "multiline_step_param",
    "table_step_param",
    "step_param",
    "scenario_step",
    "scenario_tag",
    "step_tag",
    "feature_tag",
    "step_part",
    "scenario",
    "step",
    "domain_fixture_association_value",
    "domain_fixture_property_value",
    "domain_property_constraint",
    "domain_fixture",
    "domain_association",
    "domain_property",
    "domain_entity",
    "tag",
    "feature",
    "project_user",
    "project",
    "path",
    "organization_user",
    "organization_issue_tracker_configuration",
    "organization",
    "app_user",
];

pub(super) fn prepare_thread() -> Result<(), String> {
    let _ = dotenvy::dotenv();
    std::env::var(DATABASE_URL_VARIABLE).map_err(|_| {
        format!("{DATABASE_URL_VARIABLE} must point to the test database, see tests/README.md")
    })?;
    manage_transactions_of_this_thread_with(Arc::new(SqlxTransactionManager));

    Ok(())
}

pub(super) fn max_concurrent_scenarios() -> Option<usize> {
    Some(1)
}

pub(super) fn new_scenario_storage() -> ScenarioStorage {
    ScenarioStorage::Sqlx
}

pub(super) async fn empty() -> Result<(), String> {
    run_in_transaction(async {
        let connection = current_connection()?;
        let mut connection = connection.lock().await;
        for table in TABLES_FROM_DEPENDENTS_TO_DEPENDENCIES {
            sqlx::query(&format!("DELETE FROM {table}"))
                .execute(&mut **connection)
                .await?;
        }

        Ok(())
    })
    .await
    .map_err(|error: TestDatabaseError| error.0)
}

pub(super) async fn use_step_in_a_scenario(
    step_id: Uuid,
    param_part_ids: &[Uuid],
) -> Result<(), String> {
    run_in_transaction(async {
        let connection = current_connection()?;
        let mut connection = connection.lock().await;
        let scenario_id = Uuid::new_v4();
        let scenario_step_id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO scenario (id, type, title, priority) VALUES ($1, 'regular', 'Scenario', 0)",
        )
        .bind(scenario_id)
        .execute(&mut **connection)
        .await?;
        sqlx::query(
            "INSERT INTO scenario_step (id, adverb, priority, step_id, scenario_id) \
             VALUES ($1, 'given', 0, $2, $3)",
        )
        .bind(scenario_step_id)
        .bind(step_id)
        .bind(scenario_id)
        .execute(&mut **connection)
        .await?;
        for part_id in param_part_ids {
            let param_id = Uuid::new_v4();
            sqlx::query("INSERT INTO step_param (id, type, step_id) VALUES ($1, 'inline', $2)")
                .bind(param_id)
                .bind(scenario_step_id)
                .execute(&mut **connection)
                .await?;
            sqlx::query(
                "INSERT INTO inline_step_param (id, content, step_part_id) VALUES ($1, 'value', $2)",
            )
            .bind(param_id)
            .bind(part_id)
            .execute(&mut **connection)
            .await?;
        }

        Ok(())
    })
    .await
    .map_err(|error: TestDatabaseError| error.0)
}

struct TestDatabaseError(String);

impl From<GatewayError> for TestDatabaseError {
    fn from(error: GatewayError) -> Self {
        Self(format!("The test database cannot be prepared: {error}"))
    }
}

impl From<UnexpectedError> for TestDatabaseError {
    fn from(error: UnexpectedError) -> Self {
        Self(format!("The test database cannot be prepared: {error}"))
    }
}

impl From<sqlx::Error> for TestDatabaseError {
    fn from(error: sqlx::Error) -> Self {
        GatewayError::from(error).into()
    }
}
