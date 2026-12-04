# Tích hợp adapter nghiệp vụ

Giữ các lời gọi cơ sở dữ liệu tin cậy trong adapter lưu trữ của sản
phẩm sở hữu. Ghim revision Database tương thích và đúng phiên bản crate.
Remote dùng [revision Database đã khai báo](https://github.com/cirnetlab/cirnet-remote/blob/master/.github/database-revision)
và dependency đường dẫn ngang cấp ở `=0.1.0`.

1. Cung cấp URL cấu hình rồi mở pool phù hợp. Dùng snapshot SQLite đã
   đóng hoặc pool PostgreSQL chỉ đọc cho truy vấn độc lập. Dùng
   `WritePool::reads` để đọc qua pool của dịch vụ đang chạy.
2. Kiểm tra revision mong đợi tại ranh giới sản phẩm. Áp dụng thay đổi
   schema bằng lệnh tường minh riêng, gọi `migration::migrate` với
   chuỗi revision và khóa của miền nghiệp vụ.
3. Bắt đầu giao dịch ghi có kiểu cho mỗi thao tác nguyên tử. Chọn kết
   nối theo backend, chạy SQL nghiệp vụ rồi commit hoặc rollback.
   Ánh xạ lỗi sang hợp đồng lỗi của miền tại ranh giới.
4. Giữ dữ liệu ngoài cơ sở dữ liệu và chính sách lưu giữ dưới quyền
   sản phẩm sở hữu. Diễn tập [phục hồi theo bộ](../operations/backup-and-restore.md#bộ-phục-hồi-remote)
   trước khi chuyển luồng ghi có ảnh hưởng tới catalog capture.

<!-- source: docs/en/guides/domain-integration.md -->
<!-- source-sha256: 0c840779a860d85be86601ff66a390a413d1c911f060b2d65cf7f28243538daf -->
