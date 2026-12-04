# Rust library reference

Run `cargo doc --offline --locked --no-deps --open` from the crate
checkout for the source-generated signatures.

| Public path | Available operations |
| --- | --- |
| `cirnet_database::{DbError, Pool}` | Typed read-only pool, `open_readonly`, `require_alembic_revision`, `close` |
| `cirnet_database::WritePool` | `open_existing`, `open_for_migration`, `reads`, `begin`, `close` |
| `cirnet_database::{WriteTransaction, TransactionRef}` | Borrow a typed SQLx connection with `connection`, inspect with `is_postgres` or `table_exists`, then `commit` or `rollback` |
| `cirnet_database::lock` | `DatabaseLock`, `LockSpec`, `LockError`, with `acquire`, `check` and `is_lost` on the lock |
| `cirnet_database::migration` | `AlembicMigrations`, `migrate`, `MigrationFailure` and `MigrationReport` |
| `cirnet_database::admin` | `AdminError`, `Inventory`, `health`, `inventory`, `optimize`, `provision_postgres`, backend-specific backup and restore functions |

The domain adapter matches `Postgres` or `Sqlite` on the typed enum.
Keep SQL and transaction decisions within that adapter. See
[configuration](configuration.md) and [domain integration](../guides/domain-integration.md).
