# Sao lưu và phục hồi

Đầu ra khi sao lưu và khi phục hồi SQLite cần đường dẫn tuyệt đối mới
trong thư mục có sẵn trên hệ thống tệp hỗ trợ liên kết cứng.

## SQLite

Đặt URL nguồn khi sao lưu. Engine tạo bản sao nhất quán bằng
`VACUUM INTO`. Khi phục hồi, cung cấp đường dẫn tuyệt đối tới snapshot
đã đóng và xác minh. CLI kiểm tra tính toàn vẹn trước khi công bố cả hai
loại đầu ra.

Chừa chỗ cho dữ liệu làm việc của SQLite và bản sao. Tệp đầu ra hoặc tệp phụ ở đích đã tồn tại sẽ gây lỗi. Tránh sao chép
trực tiếp tệp SQLite đang hoạt động khi chưa kiểm soát các lần ghi.

## PostgreSQL

Chọn các chương trình cục bộ `pg_dump` và `pg_restore` tương thích
bằng đường dẫn tuyệt đối. Sao lưu đọc cơ sở dữ liệu đã chọn và xuất
bản lưu trữ định dạng custom. Khi phục hồi, truyền đường dẫn tuyệt đối
tới tệp lưu trữ thông thường. Đường dẫn symlink bị từ chối. Quá trình
phục hồi dùng cơ sở dữ liệu bảo trì đã chọn để cấp phát đích mới, rồi
nạp bản lưu trữ trong một giao dịch. Nếu thất bại, kiểm tra cơ sở dữ liệu mới và dùng
đích khác khi thử lại.

Khi phục hồi, CLI dùng [tùy chọn `pg_restore`](https://www.postgresql.org/docs/18/app-pgrestore.html)
để bỏ qua chủ sở hữu và quyền gốc. Trước cutover, áp dụng quyền đã duyệt
trên cơ sở dữ liệu, schema, bảng và sequence cho role dịch vụ với quyền
tối thiểu. Kiểm tra quyền đọc, ghi
dự kiến bằng role đó, đồng thời xác nhận thao tác quản trị bị từ chối.

Giới hạn quyền truy cập thư mục đầu ra cho người vận hành được phép.
Ngân sách truyền dữ liệu là năm phút. Với bản xuất lớn hơn, dùng quy
trình đã duyệt cho cơ sở dữ liệu được chọn. Xem [tham chiếu CLI](../api/cli-reference.md)
và [yêu cầu cấp phát](provisioning.md).

## Bộ phục hồi Remote

Ghi lại revision Remote và Database đã chọn, mốc cơ sở dữ liệu và danh
mục capture. Tạm dừng tiếp nhận thao tác ghi, để công việc đang chạy kết
thúc dưới thẩm quyền điều phối hiện có rồi xác nhận các tiến trình ghi
liên quan đã dừng. Trong lúc tạm dừng ghi, sao lưu cơ sở dữ liệu và sao
chép tệp NCAP bất biến. Ghi đường dẫn tương đối, kích thước và SHA-256
của từng tệp.

Phục hồi vào cơ sở dữ liệu và thư mục capture cách ly. Kiểm tra revision,
liên kết catalog, kích thước và digest capture trước khi nhận lưu lượng.
Giữ trạng thái tạm dừng ghi trong lúc quyết định rollback. Nếu đã nhận
thao tác ghi sau cutover, kiểm kê và kiểm chứng việc phát lại hoặc hợp
nhất trước khi chuyển về. Giữ cả hai bộ phục hồi đến khi xác minh xong.
Coi journal hoặc capture không khớp là phục hồi thất bại.

<!-- source: docs/en/operations/backup-and-restore.md -->
<!-- source-sha256: 3173f6ccc63151e4a16c059c56625576ad843f428de22a7bc7f0ddb07bc46bed -->
