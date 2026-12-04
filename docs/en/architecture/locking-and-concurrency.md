# Locking and concurrency

The owning domain supplies `LockSpec` with a stable PostgreSQL key, a
SQLite lock-file suffix and a nonzero deadline. The suffix starts with
a dot followed by ASCII letters, digits, dots, hyphens or underscores.

PostgreSQL uses a dedicated connection to obtain the advisory lock and
keeps the same backend PID for later proof. Checks confirm ownership of
the exact key on that session within the selected deadline. SQLite
canonicalizes the database path, opens and verifies single-link database
and lock files, and proves that both names still refer to the original
open files. Both implementations report contention.

A failed proof is sticky for that handle. Callers decide how to act on
`LockError::Lost`. The lock mechanism is separate from the domain's
admission, lease, fencing and safe-cleanup policies. See
[migration ownership](migration-and-ownership.md) for the separate
transaction-scoped PostgreSQL migration lock.
