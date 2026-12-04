# Backup and restore

Backup outputs and SQLite restore outputs require a new absolute path in
an existing directory on a filesystem that supports hard links.

## SQLite

Set the source URL for backup. The engine makes a consistent copy using
`VACUUM INTO`. For restore, provide an absolute path to a closed, verified
snapshot. The CLI checks integrity before publishing either output.

Leave room for SQLite working data and the copy. An existing output or destination sidecar is an error. Avoid
uncontrolled filesystem copies of a live SQLite database.

## PostgreSQL

Select compatible local `pg_dump` and `pg_restore` binaries by absolute
path. Backup reads the selected database and publishes a custom-format
archive. For restore, pass an absolute path to a regular archive file.
Symlinks fail validation. Restore uses the selected maintenance database
to provision a fresh destination and applies the archive in one transaction. If it fails, inspect the new database and use a different
destination for the next attempt.

The CLI skips original ownership and grants during restore using
[`pg_restore` options](https://www.postgresql.org/docs/18/app-pgrestore.html).
Before cutover, apply the reviewed database, schema, table and sequence
grants for the product's least-privilege service role. Verify intended reads and writes
with that role, including rejection of administrative operations.

Keep output directories accessible to authorized operators. The
transfer budget is five minutes. For larger exports, follow the procedure
approved for the selected database. See the [CLI reference](../api/cli-reference.md)
and [provisioning requirements](provisioning.md).

## Remote recovery set

Record the selected Remote and Database revisions, database marker and
capture inventory. Pause mutation admission, let active work settle under
the existing scheduler authority and confirm that relevant writers are
stopped. While writes remain paused, back up the database and copy the
immutable NCAP files. Record each relative path, size and SHA-256.

Restore into an isolated database and capture directory. Verify the
revision, catalog associations, capture lengths and digests before
admitting traffic. Keep writes paused during a rollback decision. If
writes were accepted after cutover, inventory them and verify a replay
or reconciliation before switching back. Retain both recovery sets
until verification completes. Treat a journal or capture mismatch as a
failed restore.
