# Integrate a domain adapter

Keep trusted database calls inside the owning product's persistence
adapter. Pin a compatible Database revision and exact crate version.
Remote uses its checked-in
[Database revision](https://github.com/cirnetlab/cirnet-remote/blob/master/.github/database-revision)
and a sibling path dependency at `=0.1.0`.

1. Provide the configured URL and open the appropriate pool. Use a
   closed SQLite snapshot or a PostgreSQL read-only pool for standalone
   reads. Use `WritePool::reads` for reads on a running service's pool.
2. Check the expected revision at the product boundary. Apply schema
   changes through a separate explicit command which invokes
   `migration::migrate` with the domain's chain and lock key.
3. Begin a typed write transaction for each atomic operation. Match the
   backend connection, execute domain SQL and commit or roll back.
   Translate failures into the domain's error contract at the boundary.
4. Keep external data and retention policy under the product owner.
   Rehearse [paired recovery](../operations/backup-and-restore.md#remote-recovery-set)
   before a write cutover that affects a capture catalog.
