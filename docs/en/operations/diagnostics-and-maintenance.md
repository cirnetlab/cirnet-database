# Diagnostics and maintenance

`health` measures one fixed read-only query. `inventory` lists tables in
the selected schema up to 4,096 entries, then reports an inventory limit
error. The SQLite variants require a closed, consistent snapshot.
Use the [CLI reference](../api/cli-reference.md) for command syntax.

`optimize` opens an existing writable database and runs SQLite
`PRAGMA optimize` or PostgreSQL `ANALYZE`. The PostgreSQL command applies
a local 25-second statement timeout. These operations have a 30-second
SQL budget. SQLite checks that budget inside the database worker and
closes the connection before returning. Run maintenance under the
operating procedure for the selected store.

The domain owns retention, archival and removal decisions. Check the
selected database, maintenance window and domain requirements before
running planner maintenance.
