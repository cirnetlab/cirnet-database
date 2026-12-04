# Migration and ownership

Each domain owns its ordered revision names, DDL, backfills and legacy
compatibility rules. Remote retains its seven Alembic revisions. Schema
changes run through a domain migration command, for example
`cirnet-remote --migrate`.

The shared runner opens a migration pool explicitly. PostgreSQL takes a
transaction-scoped advisory lock using the domain's key. SQLite uses the
write transaction's `BEGIN IMMEDIATE`. The runner reads the
`alembic_version` marker, rejects unknown or branched revisions, and applies
the missing steps in order. A bootstrap can start with no marker. Domain
work and marker updates commit together after the last step. A failed step
rolls back the transaction.

Use one authoritative migration chain per selected database, schema and
profile. The marker name is fixed as `alembic_version`. Independent chains
require separate PostgreSQL schemas or separate SQLite files.

Ordinary connections do not run migrations. A domain adapter can call
`Pool::require_alembic_revision` to require exactly one matching marker.
See the [integration guide](../guides/domain-integration.md).
