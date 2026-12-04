# Configuration

Provide the selected `CIRNET_DATABASE_URL` through the process environment
using the deployment's approved secret source. Rust library callers pass
the URL directly to the relevant function.

The library accepts `postgresql://`, `postgres://`, and the historical
`postgresql+psycopg://` spelling. PostgreSQL archive commands use a TCP
host, explicit user and database, and optionally `sslmode=disable`,
`prefer`, `require`, `verify-ca` or `verify-full`. Other URL query
parameters are rejected by those archive commands. Select the transport
required by the environment.

SQLite accepts the SQLx `sqlite://` spelling and the historical
`sqlite:///` spelling. Use an existing file for ordinary writes. An
explicit migration may create it. SQLite backup and restore take local
absolute paths for their output files. See
[connections and transactions](../architecture/connection-and-transactions.md)
and [backup and restore](../operations/backup-and-restore.md).
