use crate::business::error::{GatewayError, UnexpectedError};
use serde::{Serialize, de::DeserializeOwned};
use sqlx::{
    PgPool,
    migrate::{Migrate, MigrateError, Migrator},
    postgres::PgPoolOptions,
};
use std::sync::LazyLock;

#[cfg(not(test))]
const DATABASE_URL_VARIABLE: &str = "DATABASE_URL";

#[cfg(test)]
pub(crate) const DATABASE_URL_VARIABLE: &str = "TEST_DATABASE_URL";

static SHARED_PG_POOL: LazyLock<PgPool> = LazyLock::new(|| {
    PgPoolOptions::new()
        .max_connections(5)
        .connect_lazy(&database_url())
        .expect("database URL should be valid")
});

fn database_url() -> String {
    let _ = dotenvy::dotenv();

    std::env::var(DATABASE_URL_VARIABLE).unwrap_or_else(|error| {
        panic!("{DATABASE_URL_VARIABLE} must be set in the environment or .env: {error}")
    })
}

pub(crate) fn shared_pg_pool() -> &'static PgPool {
    &SHARED_PG_POOL
}

pub(crate) async fn apply_migrations() -> Result<(), MigrateError> {
    let migrator = sqlx::migrate!("./migrations");

    record_migrations_already_run_by_doctrine(&migrator).await?;
    migrator.run(shared_pg_pool()).await
}

async fn record_migrations_already_run_by_doctrine(
    migrator: &Migrator,
) -> Result<(), MigrateError> {
    let mut connection = shared_pg_pool().acquire().await?;
    let doctrine_ran_migrations: bool =
        sqlx::query_scalar("SELECT to_regclass('doctrine_migration_versions') IS NOT NULL")
            .fetch_one(&mut *connection)
            .await?;

    if !doctrine_ran_migrations {
        return Ok(());
    }

    let doctrine_versions: Vec<i64> = sqlx::query_scalar(
        "SELECT CAST(SUBSTRING(version FROM 'Version([0-9]+)$') AS BIGINT) FROM doctrine_migration_versions",
    )
    .fetch_all(&mut *connection)
    .await?;

    connection.ensure_migrations_table().await?;

    for migration in migrator
        .iter()
        .filter(|migration| doctrine_versions.contains(&migration.version))
    {
        sqlx::query(
            "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time) \
             VALUES ($1, $2, TRUE, $3, 0) ON CONFLICT (version) DO NOTHING",
        )
        .bind(migration.version)
        .bind(migration.description.as_ref())
        .bind(migration.checksum.as_ref())
        .execute(&mut *connection)
        .await?;
    }

    Ok(())
}

impl From<sqlx::Error> for GatewayError {
    fn from(error: sqlx::Error) -> Self {
        gateway_error_from(error)
    }
}

pub(crate) fn gateway_error_from(error: sqlx::Error) -> GatewayError {
    eprintln!("The database failed: {error}");
    GatewayError::new(error.to_string())
}

pub(crate) fn is_unique_violation(error: &sqlx::Error) -> bool {
    matches!(error, sqlx::Error::Database(error) if error.is_unique_violation())
}

pub(crate) fn choice_of<T: DeserializeOwned>(text: String) -> Result<T, UnexpectedError> {
    serde_json::from_value(serde_json::Value::String(text)).map_err(|_| UnexpectedError)
}

pub(crate) fn text_of<T: Serialize>(choice: &T) -> Result<String, UnexpectedError> {
    match serde_json::to_value(choice).map_err(|_| UnexpectedError)? {
        serde_json::Value::String(text) => Ok(text),
        _ => Err(UnexpectedError),
    }
}
