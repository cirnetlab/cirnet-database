# Khóa và truy cập đồng thời

Miền nghiệp vụ cung cấp `LockSpec` gồm khóa PostgreSQL ổn định, hậu tố
tệp khóa SQLite và thời hạn khác không. Hậu tố bắt đầu bằng dấu chấm,
sau đó là chữ cái ASCII, chữ số, dấu chấm, dấu gạch ngang hoặc gạch dưới.

PostgreSQL dùng kết nối riêng để lấy advisory lock và giữ PID backend
đó để xác minh về sau. Phép kiểm tra xác nhận phiên vẫn giữ đúng khóa
trong thời hạn đã chọn. SQLite chuẩn hóa đường dẫn cơ sở dữ liệu, mở
và xác minh tệp dữ liệu lẫn tệp khóa chỉ có một liên kết cứng, rồi kiểm
tra các đường dẫn vẫn trỏ tới những tệp đã mở ban đầu. Cả hai backend
đều báo tranh chấp khóa.

Một lần xác minh thất bại khiến handle đó mất khóa vĩnh viễn. Bên gọi
quyết định cách xử lý `LockError::Lost`. Cơ chế khóa tách khỏi chính
sách tiếp nhận, lease, fencing và dọn dẹp an toàn của miền nghiệp vụ.
Xem [quyền sở hữu migration](migration-and-ownership.md) để biết về
khóa migration PostgreSQL theo phạm vi giao dịch.

<!-- source: docs/en/architecture/locking-and-concurrency.md -->
<!-- source-sha256: 245d48b6700d1347211bb0eb29745ebf2cda41de6290a0c9d57d185f55150be9 -->
