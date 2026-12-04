# Bắt đầu

Dùng toolchain Rust được ghim trong [rust-toolchain.toml](../../../rust-toolchain.toml).
Crate hỗ trợ Rust 1.90 trở lên và dùng SQLx 0.8.6. Tại thư mục gốc
repository, build thư viện và chương trình rồi xem cách sử dụng lệnh.

```sh
cargo build --locked --release
cargo run --locked --release -- --help
```

Thêm `--offline` vào lệnh Cargo khi các dependency đúng bản khóa và
toolchain đã chọn có sẵn trong cache.

Để kiểm tra cơ sở dữ liệu lần đầu, chọn snapshot SQLite đã đóng hoặc
PostgreSQL dùng một lần qua
[`CIRNET_DATABASE_URL`](../api/configuration.md), rồi chạy:

```sh
cargo run --locked --release -- health
cargo run --locked --release -- inventory
```

Truy vấn health thành công xác nhận khả năng kết nối. Dùng kiểm tra
schema của sản phẩm sở hữu để xác nhận revision cơ sở dữ liệu.

<!-- source: docs/en/guides/getting-started.md -->
<!-- source-sha256: 103b86d07461cc21397b64e67692dd607c02ad95d291c339a64cc17d8e4bbbac -->
