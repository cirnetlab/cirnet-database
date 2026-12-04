# Migration và quyền sở hữu

Mỗi miền nghiệp vụ sở hữu danh sách revision theo thứ tự, DDL, thao tác
bù dữ liệu và quy tắc tương thích lịch sử. Remote giữ bảy Alembic
revision. Thay đổi schema chạy qua lệnh migration của miền nghiệp vụ,
ví dụ `cirnet-remote --migrate`.

Bộ chạy dùng chung mở pool migration theo yêu cầu tường minh. PostgreSQL
lấy advisory lock trong phạm vi giao dịch với khóa do miền cung cấp.
SQLite dùng `BEGIN IMMEDIATE` của giao dịch ghi. Bộ chạy đọc mốc
`alembic_version`, từ chối revision lạ hoặc phân nhánh và chạy các bước
còn thiếu theo thứ tự. Khởi tạo có thể bắt đầu khi chưa có mốc.
Thay đổi nghiệp vụ và các mốc được commit cùng lúc sau bước cuối. Một
bước thất bại khiến giao dịch rollback.

Dùng một chuỗi migration có thẩm quyền cho mỗi cơ sở dữ liệu, schema
và profile được chọn. Tên mốc cố định là `alembic_version`. Các chuỗi
độc lập cần schema PostgreSQL riêng hoặc tệp SQLite riêng.

Kết nối thông thường không chạy migration. Adapter nghiệp vụ có thể gọi
`Pool::require_alembic_revision` để yêu cầu đúng một mốc khớp. Xem
[hướng dẫn tích hợp](../guides/domain-integration.md).

<!-- source: docs/en/architecture/migration-and-ownership.md -->
<!-- source-sha256: 091fbb1fdab92b90b8239c89a358a20d17155c6ea81b7679e7c3c72c1ede6fb2 -->
