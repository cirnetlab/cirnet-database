# Kết nối và giao dịch

`Pool::open_readonly` yêu cầu chế độ chỉ đọc của PostgreSQL và xác minh
trên từng kết nối mới. Với SQLite, phương thức kiểm tra tệp tồn tại,
không có WAL khác rỗng hay journal cần phục hồi, rồi mở ở chế độ bất biến
và chỉ truy vấn. Giữ snapshot đóng với mọi tiến trình ghi trong suốt thời
gian sử dụng. Kết nối bất biến không phát hiện thay đổi xảy ra sau khi mở.

`WritePool::open_existing` mở cơ sở dữ liệu mà không tạo mới hay đổi
schema. Truy vấn đọc trên dữ liệu đang hoạt động dùng cùng pool có kiểu.
Giao dịch ghi PostgreSQL bắt đầu với `READ COMMITTED READ WRITE`. Với
SQLite, các bản sao của cùng một pool ghi dùng chung semaphore. Việc
chờ permit và lấy kết nối cùng dùng ngân sách lấy kết nối của pool.
Driver vẫn dùng `BEGIN IMMEDIATE` và busy timeout để điều phối các pool
độc lập.

Permit của SQLite được giữ đến khi commit hoặc rollback xong. Nếu giao
dịch bị drop, giao dịch SQLx được drop trước khi trả permit. Xem chữ ký
phương thức trong [API Rust](../api/rust-library.md).

<!-- source: docs/en/architecture/connection-and-transactions.md -->
<!-- source-sha256: ba1ab6e54e5e642ed6e6186d3d8cea4f9b2bd4eb19834b96a45648d12bdb8564 -->
