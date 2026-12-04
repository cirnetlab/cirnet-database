# CIRNET Database

Rust library and native administration CLI for PostgreSQL and SQLite. This
crate owns connection setup, transaction mechanics, lock proof, migration
coordination and database operations. Applications own their schemas, domain
SQL, retention rules and data. Remote keeps its existing seven Alembic
revisions, API contracts, scheduler admission and external NCAP files.

## Rust boundary

Use the exact compatible crate version in a trusted domain persistence
adapter. `Pool::open_readonly` validates PostgreSQL read-only mode on each
new connection and requires a closed SQLite snapshot. `WritePool` opens an
existing database and shares one SQLite writer permit across clones. The
domain explicitly selects a migration, supplies the ordered revisions and
supplies its advisory lock key. The runner changes each revision marker in
the same transaction as its forward migration. `DatabaseLock` checks the
original PostgreSQL session or protected filesystem identity. A lost lock
stays lost for the lifetime of that handle.

The crate uses Rust 1.90 or later and locks SQLx 0.8.6. Use the pinned
development toolchain in `rust-toolchain.toml`. The trusted Rust adapter
receives typed backend connections, with no remote SQL endpoint. The core
pool and lock algorithms originate in Remote at
[4c6fb04](https://github.com/cirnetlab/cirnet-remote/tree/4c6fb04b252910a23960f8121cb50850e8274a3e/src/infrastructure/db).
The transfer retains existing licensing and provenance under [LICENSING.md](LICENSING.md).

## Operating commands

Set `CIRNET_DATABASE_URL` in the process environment through the approved
secret source. `health` measures one fixed read-only query. `inventory`
lists tables in the selected schema, up to 4,096 entries. `optimize`
runs SQLite planner maintenance or PostgreSQL ANALYZE. Domain retention
remains an explicit decision by the corresponding application.

```text
cirnet-database health
cirnet-database inventory
cirnet-database optimize
cirnet-database backup sqlite <absolute-new-snapshot-path>
cirnet-database restore sqlite <absolute-snapshot-path> <absolute-new-path>
cirnet-database provision <new-postgres-database>
cirnet-database backup postgres <absolute-new-dump-path> <absolute-pg_dump>
cirnet-database restore postgres <new-postgres-database> <absolute-dump-path> <absolute-pg_restore>
```

SQLite backup uses the engine's consistent `VACUUM INTO` copy, followed
by an integrity check. Provide a closed verified backup for restore. Both
operations publish at a new path on a filesystem supporting hard links in
the selected destination directory. Keep space for the database copy and
SQLite working data. The SQLite read-only health and inventory commands
also require a closed, consistent snapshot.

For PostgreSQL provisioning and restore, select a maintenance database
with a dedicated role that may create databases. Use a new lowercase
ASCII identifier. The command creates it from `template0`. Restore
applies a custom archive in one transaction in the newly created
database. If restore fails, inspect the new database and use a distinct
destination for the next attempt. The restore deliberately strips dump
ownership and grants. Before cutover, apply the deployment's reviewed
database, schema, table and sequence grants for the least-privilege
Remote service role. Check the restored database with that role, including
the intended allowed writes and rejected administrative operations. An
administrator-only restore check cannot prove application access.
PostgreSQL backup and restore use
compatible, explicitly selected local PostgreSQL built-in tools. Use a
TCP URL with an explicit user, database and required transport mode.
The CLI accepts an optional `sslmode`; other options fail explicitly.
Keep output directories accessible only to authorized operators. The
database command uses 30-second diagnostic/SQL and five-minute transfer
budgets. Use the selected database's operational procedure for larger
exports.

## Remote recovery set

Use the Remote owning service's explicit migration command. Record the
selected Remote and Database revisions, database marker and capture
inventory. For a coordinated recovery point, pause mutation admission,
let active work settle under existing scheduler authority and confirm
the relevant writers are stopped. Backup the relational state and copy
the immutable NCAP payloads while that boundary holds. Hash files and
record relative path, size and digest together. Rehearse restore into
an isolated database and capture directory. Verify the revision, catalog
associations, capture lengths and digests before admitting traffic.

Keep writes paused during a rollback decision. If writes were already
accepted after cutover, inventory them and produce a tested replay or
reconciliation before switching back. Retain the old and new recovery
sets for the operator until that verification finishes. Treat a journal
or capture mismatch as a failed restore.

`cargo test --locked` verifies the SQLite paths. The ignored PostgreSQL
test requires a disposable loopback server, a fixture administrator URL
in `CIRNET_DATABASE_TEST_POSTGRES` and compatible tool paths in
`CIRNET_DATABASE_TEST_PG_DUMP` and `CIRNET_DATABASE_TEST_PG_RESTORE`.
Use `cargo test --locked --test postgres -- --ignored`. Dispose of the
isolated server after the test, including its fixture databases.

## Tiếng Việt

Thư viện Rust và CLI quản trị native dùng PostgreSQL và SQLite. Crate
dùng chung quản lý kết nối, pool, giao dịch, khóa và việc chạy migration.
Remote giữ quyền sở hữu SQL nghiệp vụ, bảy revision, quyền điều phối Lab
và các tệp NCAP ngoài cơ sở dữ liệu.

Đặt `CIRNET_DATABASE_URL` qua nguồn bí mật được duyệt. `health` chạy
một truy vấn chỉ đọc, `inventory` liệt kê bảng trong schema được chọn,
và `optimize` cập nhật thông tin lập kế hoạch truy vấn. Dùng các hướng
dẫn vận hành phía trên để chọn đích mới tuyệt đối và công cụ PostgreSQL
tương thích. SQLite dùng `VACUUM INTO`, kiểm tra tính toàn vẹn và công
bố tại đường dẫn mới. PostgreSQL khôi phục vào cơ sở dữ liệu mới qua một
giao dịch.

Khi tạo bộ phục hồi cho Remote, tạm dừng ghi và xác nhận worker đã kết thúc
theo thẩm quyền điều phối hiện có. Sao lưu dữ liệu quan hệ cùng các tệp
NCAP bất biến, lưu đường dẫn tương đối, kích thước và SHA-256. Phục hồi
thử trong môi trường cách ly rồi kiểm tra revision, các liên kết catalog
và digest. Nếu đã có lần ghi sau cutover, kiểm kê và kiểm chứng cách phát
lại hoặc hợp nhất dữ liệu trước khi rollback.
