# Verification

The native workflow builds and tests the locked crate on Windows and Linux.
From the repository root, use:

```sh
cargo fmt --all --check
cargo test --locked --release
cargo build --locked --release
cargo doc --locked --no-deps
```

Use `--offline` on Cargo build, test and doc commands when all locked
inputs are cached. Ordinary tests include SQLite transactions, snapshot
and backup behavior, and transactional migration rollback.

The PostgreSQL integration test is ignored by default. Use a disposable
server at `127.0.0.1` or `[::1]`. Set `CIRNET_DATABASE_TEST_POSTGRES` to
the fixture superuser's URL selecting `/postgres`. The test creates
databases and roles and switches role to check service permissions. Set
absolute paths for compatible tools
in `CIRNET_DATABASE_TEST_PG_DUMP` and `CIRNET_DATABASE_TEST_PG_RESTORE`.
Run the test explicitly, then dispose of the isolated server and its
test databases.

```sh
cargo test --locked --release --test postgres -- --ignored
```

Record the exact source revision, host or target, tools, fixture scope
and test outcomes. An ignored test supplies no result. Product integration,
release acceptance and existing NV-006 gates keep their own evidence.
