# Chẩn đoán và bảo trì

`health` đo một truy vấn chỉ đọc cố định. `inventory` liệt kê bảng
trong schema được chọn, tối đa 4.096 mục, rồi báo lỗi nếu vượt giới hạn.
Với SQLite, cả hai lệnh yêu cầu snapshot đóng và nhất quán. Xem cú pháp
trong [tham chiếu CLI](../api/cli-reference.md).

`optimize` mở cơ sở dữ liệu ghi được đã tồn tại rồi chạy SQLite
`PRAGMA optimize` hoặc PostgreSQL `ANALYZE`. Lệnh PostgreSQL đặt thời
hạn 25 giây cho câu lệnh trong giao dịch. Các thao tác có ngân sách SQL
30 giây. Chạy bảo trì theo quy trình vận hành của cơ sở dữ liệu đã chọn.

Miền nghiệp vụ quyết định khi nào giữ, lưu trữ hoặc xóa dữ liệu. Kiểm
tra cơ sở dữ liệu đã chọn, khung bảo trì và yêu cầu nghiệp vụ trước khi
chạy bảo trì bộ lập kế hoạch.

<!-- source: docs/en/operations/diagnostics-and-maintenance.md -->
<!-- source-sha256: 812ca5bdb76cebb97c17291579fc0f1433e10ae6810d0b8352f7d7d4d4044234 -->
