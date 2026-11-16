# Changelog

## Unreleased

- Feat: SurrealDB 4 backend, `rango-orm-surrealdb`, opt-in (`rango-orm` features `surrealdb` / `surrealdb-mem`, `rango-orm-cli` feature `surrealdb`). The SurrealDB SDK is BUSL-1.1, so no default build links it. Models are `SCHEMAFULL` tables, the PK is the record key (auto-increment keys from a sequence), a `ForeignKey` is a `record<t>` link with `REFERENCE ON DELETE` and an existence check, M2M pivots are tables of two links. CRUD, `get_or_create` / `update_or_create`, bulk ops, the full query builder (SQL NULL semantics kept), `select_related` / `prefetch_related`, subqueries, aggregates, `values`, `select_as`, `explain_analyze` (`EXPLAIN FULL`), M2M, `atomic` / `atomic_retry`, raw SurrealQL, typed errors, `SurrealQueryExt` (`json_path_eq`, `contains`). URLs: `surrealdb://` (wss for remote hosts, ws on loopback), `surrealdb+ws|wss|http|https://`, `surrealdb+mem://`.
- Feat: the 0.3 – 0.5 query features on SurrealDB too: `filter().set(..).update()` / `filter().delete()`, `group_by` / `group_by_date` / `annotate_*` / `having` / `aggregate()`, `raw_values`, `stream()` (no server-side cursor: one response, decoded row by row), `M2M::add_many` / `add_pairs`. Dates and times are `time` types, converted at the SDK boundary (the SDK's own types are chrono). Vector columns stay PostgreSQL-only.
- Feat: `rango makemigrations` writes SurrealQL (`.surql`) for `backend = "surrealdb"`; `rango migrate`, `export`, `import`, `dump`, `restore`, `backup` work against SurrealDB with the same Rango JSON as the SQL backends.
- MSRV: Rust 1.95 (was 1.94), required by the SurrealDB 4 SDK (`std::hint::cold_path`, sysinfo 0.39).
- Internal: `Dialect::Surreal`, `BackendKind::Surreal` (new enum variants), `quote_ident_surreal`, `rango_orm_core::surreal_schema`.

## 0.5.0 (2026-11-22)

- Breaking: dates and times use the `time` crate instead of `chrono`, which is unmaintained (RUSTSEC-2026-0543). `FieldDateTime` wraps `time::OffsetDateTime` (UTC), `FieldDate` wraps `time::Date`, `FieldTime` wraps `time::Time`; the same types appear in `SqlValue`, the `RangoRow` getters and `min`/`max`. Replace `chrono` with `time` in your `Cargo.toml`; `FieldDateTime::now()` is unchanged. Stored data needs no migration: SQLite keeps the same text format, and JSON stays RFC 3339 / `YYYY-MM-DD` / `HH:MM:SS`.

- Fix: on PostgreSQL 18, deleting a row that an `ON DELETE RESTRICT` foreign key still points to returns `Error::ForeignKeyViolation` again, not `Error::Database { code: "23001" }`.

## 0.4.0 (2026-11-22)

- Security: `url` 2.5.9 in `Cargo.lock` for RUSTSEC-2026-0592 (stack overflow in `Url::origin()` on nested `blob:` URLs). Rango does not call `Url::origin()`; sqlx only parses `DATABASE_URL` with it.

- Feat: pgvector support on PostgreSQL. `FieldVector<N>` maps to `vector(N)` (dimension and finite values checked), `PgQueryExt::nearest(col, &v, k, Distance)` orders by L2 / cosine / inner-product distance with `LIMIT k`, and `within(col, &v, max, Distance)` filters by radius; both take a `FieldVector<N>` column and a `&FieldVector<N>` query, so a non-vector column or another dimension does not compile. `.all_with_distance()` returns each row with its distance, at the cost of `.all()`. `#[field(index = "cosine" | "l2" | "inner_product")]` makes `makemigrations` write the HNSW index. `makemigrations` adds `CREATE EXTENSION IF NOT EXISTS vector` and refuses vector columns on SQLite and MySQL / MariaDB.
- Feat: `QueryBuilder::stream()` decodes the rows one at a time as they arrive from the connection (constant memory, no default 1000-row cap, `.limit()` honoured) and returns a `RowStream` that implements `futures_core::Stream` with an inherent `next()`; relations are `Error::Invalid` there (all backends).
- Perf: 1000-row selects on Postgres decode as fast as hand-written sqlx (1.28 ms vs 1.30 ms in the benchmarks, from 1.46 ms): the derives implement the new `FromRow::from_row_in<R: RangoRow>` (static dispatch, inlinable getters), columns are read by position with a name check (`RangoRow::get_*_at`, `is_null_at`, `PrimaryKey::from_row_at`, all with by-name defaults), and rows are decoded as they stream from the connection. Additive: hand-written `FromRow`, `RangoRow` and `PrimaryKey` impls keep compiling.

## 0.3.1 (2026-11-20)

- Security: sqlx 0.9.1 with `libsqlite3-sys` 0.40.0 (bundled SQLite 3.54.1) for RUSTSEC-2026-0459, where SQLite before 3.54 could return uninitialized memory when opening a crafted `-wal` file. Users of 0.3.0 on SQLite can also run `cargo update -p sqlx -p libsqlite3-sys`.
- Chore: the project follows the [Vibecoding Convention](VIBECODING.md) at level 2: declaration, `CONTRIBUTING.md`, gitleaks secrets scan (pre-commit hook and CI), clippy cognitive complexity lint, `just evidence`; CI now runs on every push to `develop` / `main` and on pull requests.

## 0.3.0 (2026-11-20)

- Feat: `M2M::add_many(&pool, &from, &to_list)` links one row to a list in multi-row `INSERT`s (1000 pairs per statement, one transaction), idempotent like `add`; `M2M::set` uses the same statements (all backends).
- Feat: `M2M::add_pairs(&pool, &[(&from, &to), ..])` links arbitrary pairs with the same statements as `add_many` (all backends).
- Feat: `Error::OutOfRange { column }` for a value that does not fit its column (Postgres `22003`, MySQL / MariaDB 1264 and 1690).
- Fix: `rango makemigrations` prints a warning on stderr for each partial unique index skipped on MySQL / MariaDB.
- Fix: `rango restore` prints one neutral `note:` line instead of the long warning about recorded migrations.
- Feat: `group_by()`, `annotate_count/sum/avg/min/max()`, `having(alias, Cmp, value)` and the `aggregate()` terminal: one `SELECT ... GROUP BY ... HAVING` statement returning one map per group (one row without `group_by`), on all backends. Aliases are accepted by `order_by`.
- Feat: `filter().set(col, value).update()` and `filter().delete()` on the query builder: one `UPDATE` / `DELETE` statement run by the database, returning the rows affected (all backends). A filter only (`order_by`, `limit`, `offset`, relations are `Error::Invalid`); model hooks are not fired, like bulk ops.
- Feat: `group_by_date(col, DateTrunc::Day|Month|Year, alias)` groups by a truncated date; the key is `YYYY-MM-DD` text on every backend.
- Feat: `raw_values(&pool, sql, params)` returns `Vec<HashMap<String, SqlValue>>` for result sets that are not a model (all backends).
- Change: a value whose type does not fit the column (string column names in `eq`, `in_values`, `set`, ...) is `Error::Invalid` before any SQL runs, instead of a Postgres error or a silent SQLite / MySQL coercion.
- Fix: CSV `export` writes every field per RFC 4180 and refuses CSV without `--table`; `import` reads quoted fields, doubled quotes, embedded newlines and CRLF, and on Postgres a quoted JSON object / array goes into `json` / `jsonb` columns.
- Perf: `rango restore` and `rango import` insert in multi-row statements: 100k rows on SQLite in 0.52 s instead of 4.46 s.
- Feat: `rango restore --migrations <dir>`: a cross-backend restore records the target project's migration names when its snapshot matches the dump's schema, so `rango migrate` afterwards is a no-op (it recorded the source project's names and replayed everything).
- Fix: a failing `rango migrate` reports the line in the migration file, not PostgreSQL's source line.
- Fix: `rango makemigrations --dry-run` never prompts for renames.
- Feat: `SelectAs::explain()` shows the partial select's SQL.
- Fix: `aggregate()` ignores the model's default ordering.

## 0.2.0 (2026-11-08)

- Fix: `select_as::<P>().all()` emits the `db.query` tracing span like every other query-builder terminal (all backends).
- Fix: `bulk_update` checks column names before the empty-input shortcut, so an unknown column is `Error::Invalid` even with an empty slice (all backends).
- Fix: `rango makemigrations` on a plain Rust type (`bool`, `String`, `i32`, ...) names the Rango field type to use, like the derive does.
- Fix: `rango makemigrations` detects a `CheckConstraint` (or partial unique condition) whose SQL changed while its name stayed the same: it emits a drop then an add (SQLite: table rebuild) instead of "Nothing to migrate".
- Fix: `[models] src` in `rango.toml` is honored by `rango makemigrations` (a positional directory still overrides it).
- Fix: the CLI reads `url` from `rango.toml` as the last fallback after `--database-url` and `DATABASE_URL`, as documented (local dev only).
- Fix: `rango restore` skips migration names already in `_rango_migrations`, so it works on a database `rango migrate` already prepared (any backend). Every other conflict still fails.
- Feat: `rango restore` warns, listing the migrations it recorded as applied without running them: custom SQL in them (stored procedures, views, triggers) is not reproduced and must be re-run by hand.
- Fix: commands taking a database URL (`restore`, `dump`, `backup`, `export`, `import`, `migrate`) infer the backend from its scheme (`postgres`, `postgresql`, `mysql`, `mariadb`, `sqlite`) instead of always trusting `rango.toml`.
- Fix: `rango import` without `--table` on rows that carry no `__table` (single-table export, CSV) fails with a message asking for `--table`, instead of `relation "default" does not exist`.
- Fix: `rango dump --schema-only` reports the number of tables of the schema instead of 0.
- Docs: `makemigrations` migration file naming rule (`NNNN_<tables>.sql`, or `NNNN_auto.sql` above 40 characters).
- Breaking: `atomic_retry` (Postgres, MySQL / MariaDB) takes `AsyncFnOnce + Clone` instead of `AsyncFnMut`, and clones the closure per attempt. Its future is now `Send`, so it can go in `tokio::spawn` like `atomic` (the `AsyncFnMut` bound made rustc report "`Send` is not general enough"). State shared across attempts is captured by reference (`&AtomicU32`) instead of mutated through `&mut`.
- Feat: `impl From<FieldError> for Error` (`Error::Invalid`), so `FieldVarchar::new(..)?` works in a function returning `rango::Result`.
- Fix: `get_or_create` / `update_or_create` lookup columns and Postgres `bulk_upsert` conflict columns are checked against the model: an unknown name is `Error::Invalid` before any SQL, not a raw database error.
- Fix: MySQL / MariaDB `UniqueViolation`, `ForeignKeyViolation` and `CheckViolation` carry the constraint name (parsed from the server message, without the `table.` prefix MySQL 8 adds to unique keys). They were `None`.
- Fix: `values()` returns DECIMAL columns as `SqlValue::Decimal` (`NullDecimal` for NULL) at the column scale on SQLite and MySQL / MariaDB. MySQL gave `NullText` (data loss) and SQLite `BigInt(15)` for `15.00`.
- Feat: `WithRelated::into_inner(self) -> M`.
- Perf: SQLite bulk operations chunk at 32,000 bound parameters instead of 999 (the bundled SQLite 3.46 allows 32,766): `bulk_create` of 1,000 rows is one statement.
- Docs: `makemigrations` detection table lists renames, constraint, index and FK changes and the SQLite rebuild; `CheckConstraint::new` (not `raw`); partial unique indexes on Postgres and SQLite; typed columns first in the quick start with PostgreSQL / MySQL connect examples; `FieldPassword` hashing cost.
- Perf: `bulk_create`, `bulk_update` and `bulk_upsert` no longer open a transaction when the work is a single statement (one chunk, or the Postgres `UNNEST` path): one statement is already atomic. Several chunks still share one transaction (a savepoint inside `atomic`).
- Perf: `.exists()` runs `SELECT EXISTS(SELECT 1 ...)` instead of `SELECT COUNT(*)`, so it stops at the first matching row.
- Fix: `rango restore` records the applied migrations. The dump carries the names from `_rango_migrations` (new optional `migrations` field, dump version unchanged); restore recreates the tracking table and inserts them in the same transaction as the schema, so `rango migrate` after a restore into a fresh database is a no-op instead of replaying 0002 (`duplicate column name`). Postgres, SQLite, MySQL / MariaDB. Dumps made before this change restore as before and print a warning. A data-only restore into an existing schema leaves the tracking table alone.
- Docs: `SECURITY.md` (private reporting, supported versions) and a security requirements page mapping each claim to the test that proves it. New tests: hostile values and identifiers on every backend, TLS defaults, no bound values in errors or spans, `forbid(unsafe_code)` in every crate root (`rango-tests` was missing it).
- Docs: FK / M2M follow the target primary key type, `FieldPassword` is `TEXT`, decimal filters and `sum` / `avg` return types, rename detection in `makemigrations` (prompt, `--yes`, no terminal), real CLI output in the quick start, plain table names in examples, install snippets use `0.2` (beta: `0.2.0-beta.1`).

## 0.2.0-beta.1 (2026-11-08)

First beta of the 0.2 cycle. The API may still change between betas: pin the tag.

- Feat: `atomic_retry` on MySQL / MariaDB: retries on InnoDB deadlock (1213) and lock wait timeout (1205), both now mapped to `Error::Conflict` (they were `Error::Timeout`; Postgres `lock_timeout` is unchanged).
- Breaking: MySQL `bulk_upsert` returns `Error::Invalid` before any SQL when the table has a unique key (column or non-partial `UniqueConstraint`) other than `conflict_on`, since `ON DUPLICATE KEY UPDATE` fires on any unique key and cannot target one. The primary key is exempt, but upserting on it is rejected when another unique key exists.
- Breaking: `atomic`, `transaction` and `atomic_retry` take an async closure: `atomic(&pool, async |tx| { ... }).await?` instead of `|tx| Box::pin(async move { ... })`. The returned future is `Send`. `TxFuture` is removed.
- Breaking: the Postgres `QueryBuilder` fields `explicit_limit`, `select_related_specs` and `prefetch_specs` are no longer public (nothing outside the crate used them; the SQLite and MySQL builders never exposed fields).
- Breaking: `rango::prelude` no longer glob-exports every enabled backend (two backends gave ambiguous names). It holds the backend-agnostic items, the `connect_*` functions, the pool types and the ops of ONE backend: postgres if enabled, else sqlite, else mysql. New `rango::postgres` module next to `rango::sqlite` / `rango::mysql`; each lists that backend's ops, pool and `*QueryExt`. `just check-features` builds every feature combination.
- Breaking cleanup: removed the unused `RangoBackend` trait and the `RangoSqlitePool` / `RangoMySqlPool` newtypes; `RowError`'s field is private (use `RowError::new`); `insert_values` and the constraint-name helpers are `#[doc(hidden)]`. Dropped the unused `sqlx` dependency of `rango-orm`; `rango-orm-postgres` only needs tokio's `time` feature.
- Feat: `ForeignKey<M>` and `ManyToMany<M>` follow the target's primary key type: UUID (still the default, existing migrations unchanged), INT (`FieldInt`, `FieldAutoInt`) or BIGINT (`FieldBigInt`, `FieldAutoBigInt`). Schema, migrations (FK column, `REFERENCES`, pivot columns), decoding, `select_related`, `prefetch_related` and `M2M` all follow, on the three backends. The pivot key columns also use the target's real PK column name instead of a hard-coded `id`.
- Breaking: `Model` has an associated `type Pk` (set by the derive; a hand-written `impl Model` must set it, `uuid::Uuid` for the old behaviour). `ForeignKey<M: Model>` holds `M::Pk` (`ForeignKey::new` takes the key, `.id()` returns it) and `ManyToMany<M: Model>` holds `Vec<M::Pk>`. `From<Uuid> for ForeignKey<M>` is removed: use `ForeignKey::new(uuid)`. A foreign key to an auto-increment model is now `INT` / `BIGINT` (it could not be before). Filtering a FK column accepts the raw key (`Uuid`, `i32`, `i64`) or a `FieldUuid`.
- Deps: sqlx 0.9, syn 3, argon2 0.6, toml 1, base64 0.23, criterion 0.8. Minimum supported Rust version is now 1.94 (required by sqlx 0.9). Dynamic SQL built by Rango (identifiers through `quote_ident`, values always bound) is passed to sqlx as `AssertSqlSafe`.
- Docs: subquery decision rules — when to use a correlated `EXISTS` subquery vs a `JOIN` vs a `prefetch` (`docs/src/querying/filter.md`).
- Tests: on-demand end-to-end scenario suite (`just scenarios`), gated behind `integration-scenarios` so it never runs in CI; drives a real blog/CMS app (CRUD, relations, M2M, subquery filter, transactions, bulk) on SQLite in-memory.
- Refactor: one Rust type to column type table (`rango-orm-core::type_map`, `#[doc(hidden)]`) shared by `#[derive(Model)]` and the CLI scanner; `migration/sql.rs`, `commands/import.rs` and `migration/scanner.rs` split into submodules; `import`, `export` and `migrate` share the per-backend table listing, FK edges and cleanup handling. No behaviour change.
- Tests: the Postgres integration tests can run twice in a row on the same database (the dump tests start from an empty schema).
- Feat: `ModelHooks` are now called by `insert`, `update`, `delete`, `get_or_create` and `update_or_create` on every backend (bulk ops, query-builder writes and raw SQL never fire them). Add `#[model(hooks)]` to a model to write your own `impl ModelHooks`; otherwise the derive emits an empty one. A hook error is returned as the new `Error::Hook`; `before_*` errors cancel the write, `after_*` errors roll back only inside `atomic()`. Breaking: `ModelHooks` is a supertrait of `Model`, so a hand-written `impl Model` needs `impl ModelHooks for X {}`. `BoxFuture` and `HookResult` are exported from `rango_orm_core`.
- Perf: `bulk_update` on SQLite and MySQL / MariaDB runs one statement per chunk instead of one `UPDATE` per row: `WITH v AS (VALUES ..) UPDATE .. FROM v` on SQLite (1000 rows: 62 ms to 1.2 ms), `SET c = CASE pk WHEN .. END WHERE pk IN (..)` on MySQL (5000 rows: 2.8 s to 0.12 s; chunks capped at 100 rows). Same affected-row count, still atomic.
- License: dual-licensed under MIT OR Apache-2.0 (was MIT only).
- Refactor: the query builder is shared. `rango-orm-core` gets a DB-free `Filter` and a `Dialect` (Postgres, SQLite, MySQL) that own the filter state and every generated SELECT, COUNT, aggregate, `values`, `select_related` and `prefetch_related` statement, plus the M2M pivot SQL (`M2mSql`). Each backend `QueryBuilder` wraps a `Filter` and keeps only connection handling, value binding and row decoding (about 1,400 fewer lines). Public API and generated SQL are unchanged.
- Feat: SQLite migrations rebuild the table (create, copy, drop, rename) for changes SQLite cannot `ALTER`: column type, nullability, FK, unique, constraints. They emitted a comment before. `rango migrate` runs SQLite migrations with foreign keys off and checks `PRAGMA foreign_key_check` before each commit.
- Feat: `.explain_analyze()` on the query builder: `EXPLAIN ANALYZE` on Postgres and MySQL, `ANALYZE FORMAT=JSON` on MariaDB, `EXPLAIN QUERY PLAN` on SQLite.
- Feat: `rango migrate` reads `MIGRATE_DATABASE_URL` before `DATABASE_URL`, so migrations can use a DDL role and the app a DML-only one.
- Docs: stored procedures and functions through `raw*` (no dedicated API).
- Breaking (pre-1.0): the inner value of `FieldVarchar`, `FieldEmail`, `FieldUrl` and `FieldRange` is private, so `FieldVarchar("".into())` no longer skips validation. Build them with `new(..)` (or `TryFrom`; `Deserialize` now validates too) and read them with `as_str()` / `Deref<Target = str>` / `into_inner()` (`get()` for `FieldRange`). Rows read from the database are not re-validated.
- Fix: `FieldVarchar` and `FieldEmail` length bounds count characters, not bytes.
- Feat: clearer compiler errors. `Model`, `FromRow`, `ModelValues` and `FilterColumn` carry `#[diagnostic::on_unimplemented]` notes ("add `#[derive(Model)]`"), and the blanket filter impls are hidden from error suggestions. The derive reports an unsupported field type on the type itself and names the replacement (`Vec<u8>` → `FieldBytes`, `String` → `FieldText` / `FieldVarchar`, ...). Covered by trybuild UI tests.
- Feat: new `Error::TableMissing { table }` (Postgres 42P01, SQLite "no such table", MySQL 1146) saying to run `rango makemigrations` and `rango migrate`. Unknown column names now suggest the closest column. SQLite `UniqueViolation` (and other constraint errors) carry the failing columns as `constraint`.
- Fix: `rango makemigrations` without a terminal no longer fails with a bare NOT NULL error when a column may have been renamed: it says so and points to `--yes` or a terminal.
- Fix: `ForeignKey<M>` and `ManyToMany<M>` no longer require `M: Clone` / `Default` / `Debug` / `PartialEq`. `ForeignKey<M>` is now `Copy`, `Eq` and `Hash`.
- Feat: transactions everywhere. `Model::filter`, the `M2M` operations, `get_or_create`, `bulk_create`, `bulk_update` and `bulk_upsert` take a pool or a transaction on all three backends: `User::filter(&pool)` still works, inside `atomic()` use `User::filter(&mut **tx)`. Bulk operations run in one transaction (a savepoint inside yours).
- Feat: `bulk_update`, `bulk_upsert` and `update_or_create` on SQLite and MySQL/MariaDB, same signatures as Postgres. `update_or_create` fires update hooks when the row existed, create hooks otherwise. SQLite and MySQL `bulk_update` run one `UPDATE` per row in a transaction.
- Fix: Postgres `update_or_create` updated the row using the primary key carried by the new values; it now updates the row it found. Postgres `bulk_update` validates its column names like the other backends.
- Breaking (pre-1.0): `QueryBuilder<M>` is now `QueryBuilder<'a, M>` and holds a `Conn<'a>` (new, built from `&Pool`, `&mut Connection` or `&mut Transaction`). Postgres `RangoExecutor` and `QueryBuilder::transaction` are removed: use `atomic()`. `.explain_analyze()` takes `&mut self`. `update_or_create` takes `&pool` or `&mut *tx` (was `&mut pool`); M2M operations and `get_or_create` are generic over the executor.

## 0.1.1 (2026-11-06)

**Behavior changes to check before upgrading:**

- Breaking: `FieldDecimal<P, S>` now wraps `rust_decimal::Decimal` (re-exported as `rango::Decimal`) instead of `f64`. Construct it with `FieldDecimal("12.50".parse().unwrap())` or `FieldDecimal::from_decimal(d)`; filters take a `Decimal`, not an `f64`. `SqlValue` gains `Decimal` / `NullDecimal`, and `RangoRow` gains `get_decimal` (custom `RangoRow` impls must add it). SQLite stores decimals in a `NUMERIC` column (was `REAL`); a new migration is not generated for existing columns, which keep working.
- Model `ordering = [...]` is now applied as the default `ORDER BY` of every query builder (it was parsed and ignored). Queries on models that declare `ordering` return rows in that order unless you call `order_by`.
- Dump format version 2: binary columns are base64 strings (version 1 wrote `\x` hex and `null` on some backends). Version 1 files are still read.
- Postgres: FKs that close a cycle are created `DEFERRABLE INITIALLY IMMEDIATE`.

Changes:

- Feat: self-referencing `ManyToMany` (`followers: ManyToMany<User>`). The pivot columns are `from_<table>_id` and `to_<table>_id` when both sides are the same table; other pivots are unchanged. `M2M::add(from, to)` is directional, `reverse` goes the other way.
- Fix: `rango dump` / `restore` round-trip binary columns on every backend.
- Fix: decimals are written as JSON strings in dumps, so no digit or trailing zero is lost (`rango dump` on Postgres and MySQL wrote numbers).
- Fix: Postgres `restore` loads a cycle made only of NOT NULL FKs (`SET CONSTRAINTS ALL DEFERRED`); nullable forward FKs are filled after the inserts.
- Fix: MySQL `AlterColumnIndex` on a TEXT/BLOB column uses the same 191-byte prefix as `CREATE TABLE`; MySQL index creation on such columns no longer fails.
- Fix (SQLite): `ON DELETE RESTRICT` now returns `Error::ForeignKeyViolation` instead of `Error::Database`.
- Fix: DECIMAL/NUMERIC columns are read on MySQL and Postgres; `#[derive(Model)]` generates `FromRow` for `FieldDecimal`, FK `references` and `on_delete` in `schema()`.
- Fix: the derive sets the generated primary key for path-qualified `FieldAutoInt` / `FieldAutoBigInt`.
- Fix: SQLite `DEFAULT CURRENT_TIMESTAMP` instead of `now()`.
- Fix: the CLI scanner accepts path-qualified types and `#[derive(rango::Model)]`.
- Tests: derive/CLI contract test, a real-project end-to-end flow on every backend (migrate, queries, dump, wipe, restore), random model graphs on every backend, and runtime `ON DELETE` effects (cascade, set_null, restrict).

## 0.1.0 (2026-11-06)

First stable-track release: the full v0.1.0 to-do list is in.

- Partial selects (only / defer): `#[derive(Partial)]` + `#[partial(model = User)]` on a struct holding a subset of the model's columns, then `.select_as::<UserLite>().all()` / `.one()`. The `SELECT` lists only those columns; names and types are checked at compile time.
- Implicit primary key: `#[rango::model]` injects `pub id: FieldUuid` when the struct declares no primary key (`pk = "bigint"` / `"int"` for database-generated ids), then derives `Model`.
- CLI: `rango dump` (`--schema-only`, `--data-only`, `--table`, `--output`), `rango restore <file>` and `rango backup`. Backend-independent Rango JSON format (schema snapshot + rows), gzip for backups, files written `0600`. Restore treats the file as untrusted (names checked against the dump schema and quoted, values bound, decompressed size capped) and runs in one transaction.
- Keyset pagination: `.after(col, value)` / `.before(col, value)`, constant cost per page unlike `OFFSET`.
- Tracing: every database operation emits a `db.query` span with OpenTelemetry fields (`db.system`, `db.operation`, `db.sql.table`, `db.rows`).
- Perf (Postgres): `bulk_create` is one `INSERT … SELECT FROM UNNEST(…)` statement, one array per column, with no parameter-limit chunking (multi-row `VALUES` kept for JSON columns).
- Fix: `one()` ignored `order_by` and `offset`; it now runs the same query as `all()` capped at one row.
- Fix: `#[derive(Model)]` recognises field types written with a path (`rango::FieldUuid`, `rango::ForeignKey<User>`).
- Fix: `rango export` on Postgres wrote `null` for uuid, timestamp and other non-JSON-native columns; it now serialises every column.
- Change: `rango import` on SQLite fails on rows violating a constraint instead of skipping them silently.
- Fix: `rango import --replace` on Postgres generated invalid SQL (`ON CONFLICT DO UPDATE` without a conflict target); it now targets the primary key.
- Fix (MySQL / MariaDB): `rango import` inserted rows outside the transaction when it also ran DDL, so a failed import left partial rows.
- Fix (breaking for migrations): `makemigrations` no longer prefixes table names with the package name. The `#[derive(Model)]` table name (`table = "..."` or snake_case of the struct) is the only source of truth, so migrations create the tables the runtime queries; M2M pivots use the runtime's `m2m_pivot` names. `--prefix` and `[models] prefix` are removed (`makemigrations` fails if `prefix` is still in rango.toml). With an existing snapshot of prefixed names, the next `makemigrations` sees the old tables as dropped and the new ones as created (table renames are not detected, only column renames): it asks before dropping and would drop the data. Either rename the tables in your database by hand (`ALTER TABLE old RENAME TO new`, pivots too) and edit the snapshot to match, or regenerate the migrations on a fresh database.
- Fix: models with a circular foreign key (A -> B -> A) now migrate on Postgres and MySQL: the forward reference is emitted as `ALTER TABLE ... ADD CONSTRAINT` after all `CREATE TABLE`s.

## 0.1.0-beta.3 (2026-11-06)

First release on crates.io. `rango`, `rango-core` and `rango-cli` were already taken there, so every crate is renamed `rango-orm-*`.

**Breaking (Cargo.toml only):** depend on `rango-orm = "0.1.0-beta.3"` instead of the git `rango` crate. The library is still imported as `rango` (`use rango::prelude::*`), and the CLI binary is still `rango` (`cargo install rango-orm-cli --version 0.1.0-beta.3`). Code that used the inner crates directly renames `rango_core` → `rango_orm_core`, `rango_postgres` → `rango_orm_postgres`, and so on.

- Security (MySQL / MariaDB): TLS support. Remote hosts now default to `ssl-mode=REQUIRED` when the URL sets no mode; before, no TLS was compiled in and connections silently went over cleartext.
- Security: string column names passed to the query builder (filters, `order_by`, subqueries, `values`, aggregates, backend extensions) are checked against the model schema. An unknown name returns `Error::Invalid` before any SQL runs, instead of a database error.
- Minimum supported Rust version is now 1.89 (was declared 1.85, but current dependencies such as `uuid` already need 1.89). CI checks it.

## 0.1.0-beta.2 (2026-11-06)

**Breaking:** on SQLite and MySQL, `QueryBuilder::all()` now returns `Vec<WithRelated<M>>` (derefs to `M`), like Postgres.

- Subqueries on every backend: `where_exists` (correlated `EXISTS`, `NOT EXISTS` via `.not()`) and `in_subquery`. Subquery values stay bound parameters.
- `select_related` is one `LEFT JOIN` over the filtered/paginated rows on every backend.
- `prefetch_related` on every backend, for reverse foreign keys (`Comment::POST_ID`) and many-to-many fields (`Article::TAGS`, one `INNER JOIN` on the pivot). Keys are bound as `= ANY($1)` on Postgres, `IN (...)` in batches of 900 elsewhere.
- Typed relation columns: `select_related` / `prefetch_related` / `where_exists` take `Post::AUTHOR_ID` and infer the related model. `#[derive(Model)]` generates a constant per `ManyToMany` field.
- `M2M` operations (`add`, `remove`, `set`, `all`, `reverse`, `clear`, `exists`) on SQLite and MySQL. `set` runs in one transaction on every backend.
- Perf (Postgres): relation loading uses one pooled connection and decodes straight into `WithRelated`; key dedup is O(n) instead of quadratic.
- Fix: `rango::bulk_create` / `bulk_update` / `bulk_upsert` were missing from the Postgres facade.
- Fix: `ManyToMany` fields no longer trigger `dead_code` warnings.
- Auto-increment primary keys: `FieldAutoInt` / `FieldAutoBigInt` (`GENERATED BY DEFAULT AS IDENTITY` on Postgres, `AUTO_INCREMENT` on MySQL, rowid on SQLite). The database assigns the id on `insert`, `get_or_create` and `bulk_create`. `import` on Postgres moves identity sequences past the imported ids. `makemigrations` refuses a `ManyToMany` between models without UUID keys.
- MySQL 8.0+ / MariaDB 10.6+ backend (`rango-mysql`, feature `mysql`): CRUD, bulk create, transactions, query builder, raw SQL. UUIDs are stored as `BINARY(16)`.
- CLI: `backend = "mysql"` (or `"mariadb"`). `makemigrations` emits backtick-quoted DDL with named unique/index/FK constraints and `MODIFY COLUMN` for type and nullability changes; `migrate` uses an advisory lock; `export`/`import` round-trip UUIDs and JSON, and import runs in one transaction with FK checks off.
- Fix: `import` on Postgres and SQLite failed when a child table came before its parent in the file. Postgres now inserts tables in foreign key order, SQLite defers FK checks to commit, and both run the whole import in one transaction.
- Fix: `makemigrations` ignored `#[model(constraints = ...)]` and `ordering`, and failed on `ManyToMany` fields (the scanner printed types with a repetition instead of an interpolation).

## 0.1.0-beta.1 (2026-11-05)

First beta. The API may still change between betas: pin the tag.

- `#[derive(Model)]` with typed field types, constraints, ordering and FKs with real `ON DELETE`.
- PostgreSQL and SQLite backends: CRUD, bulk create/update/upsert, transactions (`atomic`, `atomic_retry` on Postgres), raw SQL.
- Typed query builder: `Column<M, T>` constants, so comparing a column to a value of the wrong type does not compile.
- Typed errors (`rango::Error`), TLS by default for remote Postgres, argon2id `FieldPassword`.
- `rango` CLI: `init`, `makemigrations`, `migrate`, `export`, `import`.
