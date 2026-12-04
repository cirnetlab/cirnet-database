# CIRNET Database

[English documentation](docs/en/index.md) · [Tài liệu tiếng Việt](docs/vi/index.md) · [Changelog](CHANGELOG.md)

CIRNET Database is a standalone Rust crate and native administration CLI
for PostgreSQL and SQLite. It provides connections, pools, transactions,
lock proof, migration coordination and database administration for trusted
product adapters. The owning product manages its schema and domain policy.

Use Rust 1.90 or later and the toolchain pinned in
[rust-toolchain.toml](rust-toolchain.toml). The crate locks SQLx 0.8.6.
From the checkout, build and inspect the CLI:

```sh
cargo build --locked --release
cargo run --locked --release -- --help
```

[Architecture](docs/en/architecture/overview.md) · [Rust API](docs/en/api/rust-library.md) · [CLI reference](docs/en/api/cli-reference.md) · [Backup and restore](docs/en/operations/backup-and-restore.md) · [Verification](docs/en/contributing/verification.md)

## Licensing

[License](LICENSE) · [Licensing and provenance](LICENSING.md)
