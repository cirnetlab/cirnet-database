# Tham chiếu CLI

| Lệnh | Thao tác |
| --- | --- |
| `cirnet-database --help` hoặc `-h` | In cách sử dụng lệnh |
| `cirnet-database --version` | In phiên bản package |
| `cirnet-database health` | Chạy truy vấn chỉ đọc cố định và in độ trễ theo mili giây |
| `cirnet-database inventory` | In backend, số lượng bảng và tên bảng trong dấu ngoặc kép |
| `cirnet-database optimize` | Chạy bảo trì bộ lập kế hoạch truy vấn của backend |
| `cirnet-database backup sqlite OUTPUT` | Xuất bản sao đã xác minh tới đường dẫn tuyệt đối mới |
| `cirnet-database restore sqlite INPUT OUTPUT` | Phục hồi snapshot đã đóng tới đường dẫn tuyệt đối mới |
| `cirnet-database provision NEW_DATABASE` | Tạo cơ sở dữ liệu PostgreSQL mới |
| `cirnet-database backup postgres OUTPUT ABSOLUTE_PG_DUMP` | Xuất bản lưu trữ định dạng custom tới đường dẫn tuyệt đối mới |
| `cirnet-database restore postgres NEW_DATABASE INPUT ABSOLUTE_PG_RESTORE` | Phục hồi bản lưu trữ định dạng custom vào cơ sở dữ liệu PostgreSQL mới |

Các lệnh thao tác dữ liệu dùng [`CIRNET_DATABASE_URL`](configuration.md),
ngoại trừ `restore sqlite`. Lệnh trợ giúp và phiên bản chạy được khi
chưa có URL. Lệnh thất bại ghi lỗi vào luồng lỗi chuẩn và trả mã thoát
thất bại. Xem [tài liệu vận hành](../index.md) để biết điều kiện và giới hạn.

<!-- source: docs/en/api/cli-reference.md -->
<!-- source-sha256: a7a073d8301dcabb2c7bb5f8d9fb796313c8b3c2642536406d0c4b63a689de90 -->
