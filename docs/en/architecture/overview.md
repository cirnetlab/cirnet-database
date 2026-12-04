# Architecture overview

CIRNET Database is one Rust crate with a library and a local executable.
Trusted domain adapters select the backend through the public Rust API.
The CLI calls the same library's `admin` API. The crate exposes no remote SQL
service.

| Source | Responsibility |
| --- | --- |
| [src/lib.rs](../../../src/lib.rs) and [src/error.rs](../../../src/error.rs) | Public crate types and common database errors |
| [Connection](../../../src/connection/mod.rs) | Backend URL options and SQLite snapshot validation |
| [Pool](../../../src/pool.rs) and [Transaction](../../../src/transaction.rs) | Pool lifecycle, writer admission and typed transactions |
| [Lock](../../../src/lock/mod.rs) | Original PostgreSQL session or SQLite file identity proof |
| [Migration](../../../src/migration.rs) | Transactional revision marker and domain migration runner |
| [Administration](../../../src/admin/mod.rs) | Diagnostics, maintenance, provisioning and backup/restore |
| [CLI](../../../src/main.rs) | Command parsing and process output |

Remote owns its schema, domain SQL, authorization, scheduler admission,
retention rules and NCAP data. The pool and lock algorithms originate in
[Remote at 4c6fb04](https://github.com/cirnetlab/cirnet-remote/tree/4c6fb04b252910a23960f8121cb50850e8274a3e/src/infrastructure/db).
See [licensing and provenance](../../../LICENSING.md).
