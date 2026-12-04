# Operational security

Use the deployment's secret source to provide the selected database URL
to each process. Keep connection strings out of logs, shell history and
artifacts. Use an explicit PostgreSQL transport mode that satisfies the
deployment's policy. See [configuration](../api/configuration.md).

Use separate roles for service access and database creation. Give the
service access to the reviewed schema objects. Use a distinct
administrative connection for [provisioning](provisioning.md) and restore.

Keep backups and their output directories accessible to authorized
operators. Select trusted PostgreSQL tool binaries. The library starts
these with a constrained environment and reports errors through the
documented types. Treat dumps and copied capture files as product data.
