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

## Tiếng Việt

CIRNET Database là Rust crate độc lập kèm CLI quản trị native cho
PostgreSQL và SQLite. Crate cung cấp kết nối, pool, giao dịch, xác minh
khóa, điều phối migration và quản trị cơ sở dữ liệu cho các adapter sản
phẩm tin cậy. Sản phẩm sở hữu quản lý schema và chính sách nghiệp vụ.

Dùng Rust 1.90 trở lên và toolchain được ghim trong
[rust-toolchain.toml](rust-toolchain.toml). Crate khóa SQLx 0.8.6.
Dùng [hướng dẫn bắt đầu](docs/vi/guides/getting-started.md) để build thử,
chọn cơ sở dữ liệu và kiểm tra CLI.

[Kiến trúc](docs/vi/architecture/overview.md) · [API Rust](docs/vi/api/rust-library.md) · [Tham chiếu CLI](docs/vi/api/cli-reference.md) · [Sao lưu và phục hồi](docs/vi/operations/backup-and-restore.md) · [Kiểm chứng](docs/vi/contributing/verification.md)

## Licensing · Giấy phép

[License](LICENSE) · [Licensing and provenance · Giấy phép và nguồn gốc](LICENSING.md)
