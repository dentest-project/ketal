# Business rules

The Gherkin features in `features/` describe Ketal's business rules. One feature file covers one use case.

## In-memory runtime

This runtime runs by default and needs nothing else:

```bash
cargo test
```

## SQLx runtime

The same features can also run against a real Postgres through the SQLx gateways. This runtime is an addition to the in-memory one and is enabled with the `sqlx-acceptance` Cargo feature.

### 1. Start the test database

```bash
docker compose -f tests/database/compose.yaml up -d --wait
```

The container works as follows:

- It runs Postgres 15 on port `55432`, with user `ketal`, password `ketal` and database `ketal_test`.
- It loads `tests/database/schema.sql`, then applies every Ketal migration in `migrations/`, when it starts.
- It keeps its data in memory (`tmpfs`), so restarting it gives you a fresh database.

### 2. Point the tests to it

The SQLx runtime only reads `TEST_DATABASE_URL`. It never reads `DATABASE_URL`, so it cannot empty your development database by mistake. You can set the variable in your shell or in `.env`:

```bash
TEST_DATABASE_URL=postgres://ketal:ketal@127.0.0.1:55432/ketal_test
```

### 3. Run the features

To run both runtimes:

```bash
cargo test --features sqlx-acceptance
```

To run only the SQLx runtime:

```bash
cargo test --features sqlx-acceptance business_rules_with_sqlx
```

Before each scenario, the runtime empties every table with `DELETE`. Scenarios run one at a time because they share the database.

### 4. Stop the test database

```bash
docker compose -f tests/database/compose.yaml down
```

## Refreshing the schema

`tests/database/schema.sql` is a schema-only dump of the database after all the legacy Doctrine migrations have run. The Ketal migrations in `migrations/` are applied on top of it. Refresh the dump whenever a Doctrine migration is added:

1. Migrate a fresh development database with `php bin/console doctrine:migrations:migrate` in `api/`.
2. Dump its schema, replacing `<database container>` with the name of that database's container:

```bash
docker exec <database container> pg_dump -U dentest --schema-only --no-owner --no-privileges --exclude-table=doctrine_migration_versions dentest > tests/database/schema.sql
```

If a migration adds a table, also add it to `TABLES_FROM_DEPENDENTS_TO_DEPENDENCIES` in `src/acceptance/persistence/sqlx.rs`. A table must come before the tables it references.
