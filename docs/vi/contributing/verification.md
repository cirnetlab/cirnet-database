# Kiểm chứng

Workflow native build và chạy test cho crate đúng bản khóa trên Windows
và Linux. Tại thư mục gốc repository, chạy:

```sh
cargo fmt --all --check
cargo test --locked --release
cargo build --locked --release
cargo doc --locked --no-deps
```

Dùng `--offline` cho lệnh build, test và doc của Cargo khi toàn bộ đầu
vào đúng bản khóa nằm trong cache. Test mặc định bao gồm giao dịch
SQLite, hành vi snapshot và sao lưu, cùng rollback migration trong
giao dịch.

Test tích hợp PostgreSQL mặc định ở trạng thái ignored. Dùng máy chủ
cách ly tại `127.0.0.1` hoặc `[::1]`. Đặt `CIRNET_DATABASE_TEST_POSTGRES`
thành URL của superuser thử nghiệm, chọn `/postgres`. Test tạo cơ sở dữ
liệu, tạo role và chuyển role để kiểm tra quyền dịch vụ. Đặt đường dẫn
tuyệt đối đến chương
trình tương thích trong `CIRNET_DATABASE_TEST_PG_DUMP` và
`CIRNET_DATABASE_TEST_PG_RESTORE`. Chạy test tường minh, rồi dọn máy
chủ cách ly và các cơ sở dữ liệu thử nghiệm.

```sh
cargo test --locked --release --test postgres -- --ignored
```

Ghi đúng revision nguồn, host hoặc target, công cụ, phạm vi fixture và
kết quả test. Test ignored chưa có kết quả. Kiểm chứng tích hợp sản phẩm,
nghiệm thu release và các gate NV-006 hiện có dùng bằng chứng riêng.

<!-- source: docs/en/contributing/verification.md -->
<!-- source-sha256: fd87465199f1d6112ba76b3e7fe9fad3476a0091f7bfe3078a7352a788fed689 -->
