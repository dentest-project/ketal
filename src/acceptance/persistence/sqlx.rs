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

const TABLES_FROM_DEPENDENTS_TO_DEPENDENCIES: [&str; 34] = [
    "access_token",
    "assistant_connection",
    "assistant_authorization_code",
    "assistant_authorization_request",
    "assistant",
    "feature_event",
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
