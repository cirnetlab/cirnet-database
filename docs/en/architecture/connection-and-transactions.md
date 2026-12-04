# Connections and transactions

`Pool::open_readonly` requests PostgreSQL read-only mode and verifies it
on every new connection. For SQLite it checks that the file exists and has
no non-empty WAL or journal requiring recovery, then opens it immutable
and query-only. Keep the snapshot closed to writers for its entire use.
The immutable connection cannot detect later changes.

`WritePool::open_existing` opens a database without creating it or
changing its schema. Live typed reads use the same pool. PostgreSQL
writes begin with `READ COMMITTED READ WRITE`. For SQLite, clones of one
writable pool share a writer semaphore. Acquiring its permit and checking
out a connection share the pool acquisition budget. The driver still uses
`BEGIN IMMEDIATE` and its busy timeout to coordinate independent pools.

The SQLite permit remains held through commit or rollback. When a
transaction is dropped, its SQLx transaction drops before the permit.
Use [the Rust API](../api/rust-library.md) for method signatures.
