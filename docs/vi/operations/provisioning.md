# Cấp phát cơ sở dữ liệu

Để cấp phát PostgreSQL, chọn cơ sở dữ liệu bảo trì bằng role chuyên
dụng có quyền tạo cơ sở dữ liệu. Cung cấp kết nối đó qua
[`CIRNET_DATABASE_URL`](../api/configuration.md).

```text
cirnet-database provision NEW_DATABASE
```

Chọn định danh mới dài tối đa 63 ký tự ASCII. Định danh bắt đầu bằng
chữ cái thường và chỉ gồm chữ cái thường, chữ số và dấu gạch dưới.
Các tên dành riêng `postgres`, `template0` và `template1` bị từ chối.
Thao tác tạo cơ sở dữ liệu từ `template0` dưới role đang kết nối và
thất bại nếu tên đã được sử dụng.

Áp dụng schema qua lệnh migration tường minh của sản phẩm sở hữu. Áp
dụng quyền cho role dịch vụ đã được duyệt rồi kiểm tra kết nối, revision
và quyền truy cập dự kiến. Để khởi tạo SQLite, dùng lệnh migration của
sản phẩm với đường dẫn tệp mới.

<!-- source: docs/en/operations/provisioning.md -->
<!-- source-sha256: 168d421834f634385737c4e45dff3fd9e58d9b2ba79d7fa0f9412d3062f2871d -->
