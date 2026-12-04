# CLI reference

| Command | Operation |
| --- | --- |
| `cirnet-database --help` or `-h` | Print command usage |
| `cirnet-database --version` | Print the package version |
| `cirnet-database health` | Run the fixed read-only health query and print latency in milliseconds |
| `cirnet-database inventory` | Print the backend, table count and quoted table names |
| `cirnet-database optimize` | Run backend planner maintenance |
| `cirnet-database backup sqlite OUTPUT` | Publish a verified copy at a new absolute path |
| `cirnet-database restore sqlite INPUT OUTPUT` | Restore a closed snapshot to a new absolute path |
| `cirnet-database provision NEW_DATABASE` | Create a fresh PostgreSQL database |
| `cirnet-database backup postgres OUTPUT ABSOLUTE_PG_DUMP` | Publish a custom archive at a new absolute path |
| `cirnet-database restore postgres NEW_DATABASE INPUT ABSOLUTE_PG_RESTORE` | Restore a custom archive to a new PostgreSQL database |

Data commands use [`CIRNET_DATABASE_URL`](configuration.md) except
`restore sqlite`. Help and version work without a database URL. Failed
commands print an error to standard error and return a failing exit
status. See [operations](../index.md) for prerequisites and limits.
