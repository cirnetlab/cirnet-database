# Bảo mật vận hành

Dùng nguồn bí mật của môi trường triển khai để cung cấp URL cơ sở dữ
liệu đã chọn cho từng tiến trình. Giữ chuỗi kết nối ngoài log, lịch sử
shell và artifact. Chọn tường minh chế độ truyền tải PostgreSQL đáp ứng
chính sách triển khai. Xem [cấu hình](../api/configuration.md).

Dùng role riêng cho truy cập dịch vụ và tạo cơ sở dữ liệu. Cấp cho
dịch vụ quyền truy cập đối tượng schema đã được duyệt. Dùng kết nối
quản trị riêng để [cấp phát](provisioning.md) và phục hồi.

Giới hạn truy cập bản sao lưu và thư mục đầu ra cho người vận hành
được phép. Chọn chương trình PostgreSQL tin cậy. Thư viện chạy chúng
trong môi trường giới hạn và báo lỗi qua các kiểu đã mô tả. Xử lý bản
dump và bản sao tệp capture như dữ liệu của sản phẩm.

<!-- source: docs/en/operations/security.md -->
<!-- source-sha256: fb25634cccb37f98e8162f5cee2bb83d62c348ff1158085d35896e1d5928bf58 -->
