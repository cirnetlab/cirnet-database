# Phát triển

Dùng toolchain phát triển được ghim trong
[rust-toolchain.toml](../../../rust-toolchain.toml). Đọc
[sơ đồ kiến trúc](../architecture/overview.md) trước khi di chuyển thành
phần. Giữ tùy chọn backend, việc cấp kết nối qua pool và vòng đời giao
dịch trong các module riêng. Đặt SQL và chính sách nghiệp vụ trong
adapter của sản phẩm tương ứng.

Giữ các kiểu công khai ở gốc crate, đường dẫn `admin`, `lock`,
`migration` và điểm vào CLI. Rà soát [API Rust](../api/rust-library.md)
và [tham chiếu CLI](../api/cli-reference.md) khi thay đổi được phê duyệt
ảnh hưởng đến một trong hai hợp đồng. Dùng
[hướng dẫn kiểm chứng](verification.md) để chọn các kiểm tra bị ảnh hưởng.
Giữ văn bản pháp lý và nguồn gốc trong [hồ sơ giấy phép](../../../LICENSING.md).

<!-- source: docs/en/contributing/development.md -->
<!-- source-sha256: 76ac43d4bf3db6f8e2d09316fb0b02cb25ce8bf2e4ec41348a323cacdd785d4d -->
