# Cấu hình

Cung cấp `CIRNET_DATABASE_URL` đã chọn qua môi trường tiến trình bằng
nguồn bí mật được môi trường triển khai phê duyệt. Bên gọi thư viện
Rust truyền URL trực tiếp cho hàm tương ứng.

Thư viện chấp nhận `postgresql://`, `postgres://` và dạng lịch sử
`postgresql+psycopg://`. Các lệnh lưu trữ PostgreSQL dùng máy chủ TCP,
người dùng và cơ sở dữ liệu chỉ định tường minh, cùng tùy chọn
`sslmode=disable`, `prefer`, `require`, `verify-ca` hoặc `verify-full`.
Những lệnh này từ chối các tham số truy vấn URL khác. Chọn chế độ truyền
tải phù hợp với yêu cầu môi trường.

SQLite chấp nhận dạng SQLx `sqlite://` và dạng lịch sử `sqlite:///`.
Dùng tệp có sẵn cho thao tác ghi thông thường. Migration tường minh có
thể tạo tệp. Lệnh sao lưu và phục hồi SQLite nhận đường dẫn tuyệt đối
cục bộ cho tệp đầu ra. Xem
[kết nối và giao dịch](../architecture/connection-and-transactions.md)
và [sao lưu và phục hồi](../operations/backup-and-restore.md).

<!-- source: docs/en/api/configuration.md -->
<!-- source-sha256: 8ed3d6dc068813b6191d78b3d7460862e09afc20a80ea51d107f12efcadbcce5 -->
