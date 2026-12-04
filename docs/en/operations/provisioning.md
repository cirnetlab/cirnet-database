# Provisioning

For PostgreSQL provisioning, select a maintenance database using a
dedicated role that can create databases. Provide that connection through
[`CIRNET_DATABASE_URL`](../api/configuration.md).

```text
cirnet-database provision NEW_DATABASE
```

Choose a new identifier of at most 63 ASCII characters. It must start
with a lowercase letter and use only lowercase letters, digits and
underscores. The reserved names `postgres`, `template0` and `template1`
are rejected. The operation creates a database from `template0` under
the connected role and fails if the name is already in use.

Apply the owning product's schema through its explicit migration
command. Apply the reviewed service-role grants and verify connectivity,
revision and intended service access. For SQLite initialization use the
product's migration command with a new file path.
