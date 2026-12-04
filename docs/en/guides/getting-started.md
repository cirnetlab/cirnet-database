# Getting started

Use the Rust toolchain pinned in [rust-toolchain.toml](../../../rust-toolchain.toml).
The crate supports Rust 1.90 or later and uses SQLx 0.8.6. From the
repository root, build the library and binary and check the command usage.

```sh
cargo build --locked --release
cargo run --locked --release -- --help
```

Add `--offline` to the Cargo commands when the locked dependencies and
the selected toolchain are already cached.

For a first database check, select an existing closed SQLite snapshot or
a disposable PostgreSQL database with
[`CIRNET_DATABASE_URL`](../api/configuration.md), then run:

```sh
cargo run --locked --release -- health
cargo run --locked --release -- inventory
```

A successful health query confirms connectivity. Use the owning product's
schema check to confirm the database revision.
