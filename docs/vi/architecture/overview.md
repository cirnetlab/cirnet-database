# Tổng quan kiến trúc

CIRNET Database là một Rust crate gồm thư viện và chương trình dòng lệnh
cục bộ. Adapter nghiệp vụ tin cậy chọn backend qua API Rust công khai.
CLI gọi API `admin` của cùng thư viện. Crate không cung cấp dịch vụ SQL
qua mạng.

| Mã nguồn | Trách nhiệm |
| --- | --- |
| [src/lib.rs](../../../src/lib.rs) và [src/error.rs](../../../src/error.rs) | Kiểu công khai của crate và lỗi cơ sở dữ liệu dùng chung |
| [Kết nối](../../../src/connection/mod.rs) | Tùy chọn URL theo backend và kiểm tra snapshot SQLite |
| [Pool](../../../src/pool.rs) và [Giao dịch](../../../src/transaction.rs) | Vòng đời pool, cấp quyền ghi và giao dịch có kiểu |
| [Khóa](../../../src/lock/mod.rs) | Xác minh phiên PostgreSQL ban đầu hoặc định danh tệp SQLite |
| [Migration](../../../src/migration.rs) | Mốc phiên bản trong giao dịch và bộ chạy migration nghiệp vụ |
| [Quản trị](../../../src/admin/mod.rs) | Chẩn đoán, bảo trì, cấp phát, sao lưu và phục hồi |
| [CLI](../../../src/main.rs) | Phân tích lệnh và xuất kết quả tiến trình |

Remote sở hữu schema, SQL nghiệp vụ, phân quyền, quyết định tiếp nhận
của bộ điều phối, chính sách lưu giữ và dữ liệu NCAP. Thuật toán pool và
khóa có nguồn gốc từ [Remote tại 4c6fb04](https://github.com/cirnetlab/cirnet-remote/tree/4c6fb04b252910a23960f8121cb50850e8274a3e/src/infrastructure/db).
Xem [giấy phép và nguồn gốc](../../../LICENSING.md).

<!-- source: docs/en/architecture/overview.md -->
<!-- source-sha256: 0850577f5131b50167b51a3af707b72199f0a6b961eedc77b59d78bdab2f31a4 -->
