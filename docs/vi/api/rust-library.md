# Tham chiếu thư viện Rust

Chạy `cargo doc --offline --locked --no-deps --open` tại checkout của
crate để xem chữ ký sinh từ mã nguồn.

| Đường dẫn công khai | Thao tác hiện có |
| --- | --- |
| `cirnet_database::{DbError, Pool}` | Pool chỉ đọc có kiểu, `open_readonly`, `require_alembic_revision`, `close` |
| `cirnet_database::WritePool` | `open_existing`, `open_for_migration`, `reads`, `begin`, `close` |
| `cirnet_database::{WriteTransaction, TransactionRef}` | Mượn kết nối SQLx có kiểu qua `connection`, kiểm tra bằng `is_postgres` hoặc `table_exists`, rồi `commit` hoặc `rollback` |
| `cirnet_database::lock` | `DatabaseLock`, `LockSpec`, `LockError`, cùng `acquire`, `check` và `is_lost` trên khóa |
| `cirnet_database::migration` | `AlembicMigrations`, `migrate`, `MigrationFailure` và `MigrationReport` |
| `cirnet_database::admin` | `AdminError`, `Inventory`, `health`, `inventory`, `optimize`, `provision_postgres` và các hàm sao lưu, phục hồi theo backend |

Adapter nghiệp vụ chọn nhánh `Postgres` hoặc `Sqlite` của enum có kiểu.
Giữ SQL và quyết định giao dịch trong adapter đó. Xem [cấu hình](configuration.md)
và [tích hợp nghiệp vụ](../guides/domain-integration.md).

<!-- source: docs/en/api/rust-library.md -->
<!-- source-sha256: 510427ef493a24ed3430807072b6cb712a680be98433f53f68e6e56bd6e620bf -->
